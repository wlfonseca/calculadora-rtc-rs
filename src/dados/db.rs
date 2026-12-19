//! Acesso ao banco SQLite de referência, somente leitura.
//!
//! Uma conexão por thread de trabalho (`thread_local!`), aberta com `SQLITE_OPEN_READ_ONLY`
//! (e `immutable=1` quando configurado). Nenhum `PRAGMA` é executado: nada aqui escreve no arquivo.
//! Valores `REAL` nunca saem do SQLite como número: as consultas fazem `CAST(col AS TEXT)`
//! na lista do SELECT e o texto vira `Decimal` (ver `real.rs`).

use super::erro::Falha;
use rusqlite::types::Value;
use rusqlite::{Connection, OpenFlags, ToSql};
use std::cell::RefCell;

/// Uma linha de resultado.
pub type Linha = Vec<Value>;

pub struct Db {
    uri: String,
}

thread_local! {
    static CONEXAO: RefCell<Option<(String, Connection)>> = const { RefCell::new(None) };
}

fn codificar(caminho: &str) -> String {
    let mut s = String::from("file:");
    for c in caminho.chars() {
        match c {
            '%' => s.push_str("%25"),
            '?' => s.push_str("%3f"),
            '#' => s.push_str("%23"),
            _ => s.push(c),
        }
    }
    s.push_str("?mode=ro");
    s
}

impl Db {
    /// `immutable`: o arquivo está em mídia só de leitura e ninguém o altera (ignora travas e journal).
    pub fn novo(caminho: &str, immutable: bool) -> Db {
        let mut uri = codificar(caminho);
        if immutable {
            uri.push_str("&immutable=1");
        }
        Db { uri }
    }

    /// Abre (na primeira vez em cada thread) e confere que o arquivo é um banco legível.
    pub fn verificar(&self) -> Result<(), String> {
        self.com(|c| c.query_row("SELECT COUNT(*) FROM sqlite_master", [], |r| r.get::<_, i64>(0)).map(|_| ()))
            .map_err(|_| "banco ilegível".to_string())
    }

    fn com<T>(&self, f: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> Result<T, Falha> {
        CONEXAO.with(|cell| {
            let mut slot = cell.borrow_mut();
            let reabrir = match &*slot {
                Some((uri, _)) => *uri != self.uri,
                None => true,
            };
            if reabrir {
                let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI | OpenFlags::SQLITE_OPEN_NO_MUTEX;
                match Connection::open_with_flags(&self.uri, flags) {
                    Ok(c) => *slot = Some((self.uri.clone(), c)),
                    Err(e) => return Err(Falha::sistema(&e.to_string())),
                }
            }
            match &*slot {
                Some((_, c)) => f(c).map_err(|e| Falha::sistema(&e.to_string())),
                None => Err(Falha::sistema("sem conexão")),
            }
        })
    }

    /// Executa o SQL (nomes `:x` ligados por `named`) e devolve todas as linhas.
    pub fn linhas(&self, sql: &str, named: &[(&str, &dyn ToSql)]) -> Result<Vec<Linha>, Falha> {
        self.com(|c| {
            let mut st = c.prepare(sql)?;
            let n = st.column_count();
            let mut rows = st.query(named)?;
            let mut out = Vec::new();
            while let Some(r) = rows.next()? {
                let mut l = Vec::with_capacity(n);
                for i in 0..n {
                    l.push(r.get::<_, Value>(i)?);
                }
                out.push(l);
            }
            Ok(out)
        })
    }

    /// SQL com parâmetros posicionais (usado só quando a lista varia, como `IN (?,?,?)`).
    pub fn linhas_pos(&self, sql: &str, pos: &[Value]) -> Result<Vec<Linha>, Falha> {
        self.com(|c| {
            let mut st = c.prepare(sql)?;
            let n = st.column_count();
            let mut rows = st.query(rusqlite::params_from_iter(pos.iter()))?;
            let mut out = Vec::new();
            while let Some(r) = rows.next()? {
                let mut l = Vec::with_capacity(n);
                for i in 0..n {
                    l.push(r.get::<_, Value>(i)?);
                }
                out.push(l);
            }
            Ok(out)
        })
    }

    /// `SELECT EXISTS(...)` ou `CASE WHEN ... THEN 1 ELSE 0 END`: verdadeiro se a primeira coluna for diferente de zero.
    pub fn existe(&self, sql: &str, named: &[(&str, &dyn ToSql)]) -> Result<bool, Falha> {
        let l = self.linhas(sql, named)?;
        Ok(matches!(l.first().and_then(|r| r.first()), Some(Value::Integer(i)) if *i != 0))
    }
}

/// Texto da coluna `i` (None se nulo ou se não for texto).
pub fn txt(l: &Linha, i: usize) -> Option<&str> {
    match l.get(i) {
        Some(Value::Text(s)) => Some(s.as_str()),
        _ => None,
    }
}

/// Inteiro da coluna `i`.
pub fn int(l: &Linha, i: usize) -> Option<i64> {
    match l.get(i) {
        Some(Value::Integer(v)) => Some(*v),
        _ => None,
    }
}

/// Representação textual de qualquer valor, como o `toString()` do objeto que o driver Java entregaria.
pub fn como_texto(l: &Linha, i: usize) -> Option<String> {
    match l.get(i) {
        Some(Value::Text(s)) => Some(s.clone()),
        Some(Value::Integer(v)) => Some(v.to_string()),
        _ => None,
    }
}

/// `m[i] != null && ((Number) m[i]).intValue() != 0`
pub fn bool_int(l: &Linha, i: usize) -> bool {
    matches!(int(l, i), Some(v) if v != 0)
}
