//! Leitura do corpo como o Jackson do serviço: BOM aceito, só o primeiro valor da raiz conta (o resto é ignorado) e as
//! mensagens dos erros de sintaxe mais comuns são as dele. Erro de sintaxe fora desses casos cai numa mensagem genérica.
// A CONFIRMAR: números malformados (`01`, `1.`), literais errados (`tru`) e erros em nome de campo têm mensagens
// próprias no Jackson, não reproduzidas aqui; ver a seção de pendências de docs/regras-regime-regular.md.

use super::cod::{Erro, ILEGIVEL};
use super::entrada::R;
use crate::json::Json;

fn ilegivel(m: &str) -> Erro {
    Erro::novo(&ILEGIVEL, ["JSON parse error: ", m].concat())
}

const VALOR_ESPERADO: &str = "expected a valid value (JSON String, Number, Array, Object or token 'null', 'true' or 'false')";

/// Texto do Jackson para o caractere inesperado.
fn caractere(c: char) -> String {
    if (c as u32) < 0x20 || c as u32 == 0x7f {
        ["(CTRL-CHAR, code ", &(c as u32).to_string(), ")"].concat()
    } else {
        ["'", &c.to_string(), "' (code ", &(c as u32).to_string(), ")"].concat()
    }
}

struct Sc<'a> {
    s: &'a str,
    b: &'a [u8],
    i: usize,
    /// Contêineres abertos: (é objeto, linha, coluna) do marcador de início.
    abertos: Vec<(bool, usize, usize)>,
}

impl Sc<'_> {
    fn posicao(&self, i: usize) -> (usize, usize) {
        let antes = &self.s[..i];
        let linha = antes.matches('\n').count() + 1;
        let ini = antes.rfind('\n').map_or(0, |p| p + 1);
        (linha, antes[ini..].chars().count() + 1)
    }

    fn ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }

    fn fim(&self) -> Erro {
        match self.abertos.last() {
            Some((obj, l, c)) => ilegivel(
                &["Unexpected end-of-input: expected close marker for ", if *obj { "Object" } else { "Array" }, " (start marker at [Source: REDACTED (`StreamReadFeature.INCLUDE_SOURCE_IN_LOCATION` disabled); line: ", &l.to_string(), ", column: ", &c.to_string(), "])"].concat(),
            ),
            None => ilegivel("No content to map due to end-of-input"),
        }
    }

    fn inesperado(&self, motivo: &str) -> Erro {
        let c = self.s[self.i..].chars().next().unwrap_or(' ');
        if c == '/' {
            return ilegivel("Unexpected character ('/' (code 47)): maybe a (non-standard) comment? (not recognized as one since Feature 'ALLOW_COMMENTS' not enabled for parser)");
        }
        ilegivel(&["Unexpected character (", &caractere(c), "): ", motivo].concat())
    }

    fn valor(&mut self) -> Result<(), Erro> {
        self.ws();
        let c = match self.b.get(self.i) {
            Some(c) => *c,
            None => return Err(self.fim()),
        };
        match c {
            b'{' => self.objeto(),
            b'[' => self.vetor(),
            b'"' => self.texto(),
            b'-' | b'0'..=b'9' => {
                self.i += 1;
                while self.i < self.b.len() && matches!(self.b[self.i], b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-') {
                    self.i += 1;
                }
                Ok(())
            }
            b't' | b'f' | b'n' => {
                let lit: &[u8] = match c {
                    b't' => b"true",
                    b'f' => b"false",
                    _ => b"null",
                };
                if self.b[self.i..].starts_with(lit) {
                    self.i += lit.len();
                    Ok(())
                } else {
                    Err(ilegivel("Unrecognized token"))
                }
            }
            _ => Err(self.inesperado(VALOR_ESPERADO)),
        }
    }

    fn texto(&mut self) -> Result<(), Erro> {
        self.i += 1;
        while self.i < self.b.len() {
            match self.b[self.i] {
                b'"' => {
                    self.i += 1;
                    return Ok(());
                }
                b'\\' => self.i += 2,
                c if c < 0x20 => {
                    return Err(ilegivel(&["Illegal unquoted character ((CTRL-CHAR, code ", &c.to_string(), ")): has to be escaped using backslash to be included in string value"].concat()))
                }
                _ => self.i += 1,
            }
        }
        Err(ilegivel("Unexpected end-of-input in VALUE_STRING"))
    }

    fn objeto(&mut self) -> Result<(), Erro> {
        let (l, c) = self.posicao(self.i);
        self.abertos.push((true, l, c));
        self.i += 1;
        self.ws();
        if self.b.get(self.i) == Some(&b'}') {
            self.i += 1;
            self.abertos.pop();
            return Ok(());
        }
        loop {
            self.ws();
            match self.b.get(self.i) {
                None => return Err(self.fim()),
                Some(b'"') => {}
                Some(_) => return Err(self.inesperado("was expecting double-quote to start field name")),
            }
            if let Err(e) = self.texto() {
                return Err(if e.detail.as_deref() == Some("JSON parse error: Unexpected end-of-input in VALUE_STRING") { ilegivel("Unexpected end-of-input in FIELD_NAME") } else { e });
            }
            self.ws();
            match self.b.get(self.i) {
                None => return Err(self.fim()),
                Some(b':') => self.i += 1,
                Some(_) => return Err(self.inesperado("was expecting a colon to separate field name and value")),
            }
            self.valor()?;
            self.ws();
            match self.b.get(self.i) {
                None => return Err(self.fim()),
                Some(b',') => self.i += 1,
                Some(b'}') => {
                    self.i += 1;
                    self.abertos.pop();
                    return Ok(());
                }
                Some(_) => return Err(self.inesperado("was expecting comma to separate Object entries")),
            }
        }
    }

    fn vetor(&mut self) -> Result<(), Erro> {
        let (l, c) = self.posicao(self.i);
        self.abertos.push((false, l, c));
        self.i += 1;
        self.ws();
        if self.b.get(self.i) == Some(&b']') {
            self.i += 1;
            self.abertos.pop();
            return Ok(());
        }
        loop {
            self.valor()?;
            self.ws();
            match self.b.get(self.i) {
                None => return Err(self.fim()),
                Some(b',') => self.i += 1,
                Some(b']') => {
                    self.i += 1;
                    self.abertos.pop();
                    return Ok(());
                }
                Some(_) => return Err(self.inesperado("was expecting comma to separate Array entries")),
            }
        }
    }
}

/// Corpo como JSON. `assinatura` é a do método do controlador, usada na mensagem de corpo ausente.
pub fn ler(corpo: &[u8], assinatura: &str) -> R<Json> {
    let falta = || Erro::novo(&ILEGIVEL, ["Required request body is missing: ", assinatura].concat());
    if corpo.is_empty() {
        return Err(falta());
    }
    let bytes = corpo.strip_prefix(&[0xEF, 0xBB, 0xBF][..]).unwrap_or(corpo);
    let txt = match std::str::from_utf8(bytes) {
        Ok(t) => t,
        Err(e) => {
            let p = e.valid_up_to();
            let b = bytes[p];
            let meio = (0xC2..0xF5).contains(&b);
            let (nome, byte) = if meio { ("middle", bytes.get(p + 1).copied().unwrap_or(b)) } else { ("start", b) };
            return Err(ilegivel(&["Invalid UTF-8 ", nome, " byte 0x", &format!("{:x}", byte)].concat()));
        }
    };
    if txt.trim().is_empty() {
        return Err(ilegivel("No content to map due to end-of-input"));
    }
    let mut sc = Sc { s: txt, b: txt.as_bytes(), i: 0, abertos: Vec::new() };
    sc.valor()?;
    let fim = sc.i;
    // só o primeiro valor da raiz é lido; o que vem depois é ignorado
    match crate::json::parse(&txt[..fim]) {
        Ok(Json::Null) => Err(falta()),
        Ok(j) => Ok(j),
        Err(e) => Err(ilegivel(&e.to_string())),
    }
}
