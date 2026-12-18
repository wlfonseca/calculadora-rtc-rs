# Decisões de projeto

## Dependências

**Uma só: `rusqlite`** (ver a seção SQLite abaixo). Todo o resto é código próprio. Justificativa, item a item:

- **Inteiro grande**: implementação própria (`src/decimal/mag.rs`, cerca de 250 linhas: soma, subtração, multiplicação escolar, divisão de Knuth D, potências de 10 e texto decimal). O motor só precisa dessas operações; `num-bigint` traria `num-traits`, `num-integer` e código de bit a bit, genéricos e de números aleatórios que o linker até removeria, mas com mais superfície e tempo de compilação. A divisão é validada por testes de identidade `q*v + r = u` com números de até 9 limbs e contra `u128`.
- **JSON**: leitor/escritor próprio em `src/json/` (ver a seção JSON abaixo). Sem `serde_json`.
- **HTTP**: decidido, servidor próprio sobre `std::net` (seção HTTP abaixo). Sem `tokio`, `axum`, `hyper`, `reqwest` nem `tiny_http`.
- **Ponto flutuante**: proibido (`f64`/`f32` não aparecem no código; os `REAL` do banco entram como texto, ver a seção SQLite).
- **SQLite**: `rusqlite` com o SQLite compilado junto (`bundled`), a única dependência externa.

## JSON

**Decisão**: módulo próprio `src/json/` (cerca de 400 linhas, sem dependências, sem `f64`). Enum `Json` (`Null`, `Bool`, `Num(String)`, `Str`, `Arr`, `Obj(Vec<(String, Json)>)`), `parse(&str)`, `to_string_compact()` e um construtor de objeto com dois modos de nulo (`Omit`, que é o `NON_NULL` do Jackson, e `Write`).

**Motivo**: o formato é fechado e os números precisam ser texto (o leitor nunca os passa por ponto flutuante; `0.10` mantém o zero, `-0` e `1E-8` saem como entraram) e, na saída, `Decimal::to_string()` imita o `BigDecimal.toString()` do Java (`0E-8`). `serde_json` obrigaria a contornar `f64` com `arbitrary_precision` e traz `serde`, `itoa`, `ryu` e `memchr`.

**Regras**:
- Escape de string igual ao `JsonStringEncoder` do Jackson: `"` `\` e controles abaixo de 0x20 (`\b \t \n \f \r`, o resto `\u00XX` com hexadecimais maiúsculos); `/`, DEL (0x7f), U+2028 e não ASCII saem crus.
- O leitor aceita a gramática estrita de JSON (sem zeros à esquerda, sem `+`, sem vírgula final, sem BOM), preserva ordem e chaves duplicadas (`get` devolve a primeira), rejeita aninhamento acima de 512 níveis e erra com posição (deslocamento, linha e coluna). Substitutos \uD800-\uDFFF soltos são rejeitados (não existem em `String` do Rust; o Jackson os aceitaria e trocaria na saída).
- `to_string_indented(n)` existe só para reproduzir os `request.json` do corpus, escritos à mão com `"k": v` e indentação de 2 espaços (52 arquivos) ou 4 (1 arquivo), com ou sem `\n` final (33 têm). Os `response.json`, escritos pelo Jackson, são compactos e sem `\n` final.

**Prova**: `tests/json_corpus.rs` faz parse e reescrita dos 53 `response.json` (compacto, idênticos byte a byte) e dos 53 `request.json` (indentado, idênticos descontando o `\n` final opcional).

**Custo medido** (musl, release, `main` experimental lendo stdin, `parse` e `to_string_compact`, não commitado): 393.976 bytes contra 381.624 da base, ou seja, cerca de 12 KiB.

## SQLite (`src/dados/`)

**Decisão (18/12/2026).** Ler o banco de referência com o SQLite de verdade, para reproduzir o mesmo SQL e a mesma ordem do Java (que também usa o SQLite em C). Uma implementação própria do formato `.db` e do planejador de consultas não daria a mesma ordem nas listas sem `ORDER BY` (rotas 1, 2, 5, 14, 23 e `tiposDfeClassificacao`).

**Dependência.** `rusqlite = { version = "=0.44.0", default-features = false, features = ["bundled"] }`, versão exata (o `Cargo.lock` é versionado). Traz `libsqlite3-sys 0.41.0` (SQLite **3.55.0**, compilado com o `cc` da VM, `musl-gcc` no alvo musl), `bitflags`, `fallible-iterator`, `fallible-streaming-iterator` e `smallvec`; em tempo de build, `cc`, `shlex`, `find-msvc-tools`, `pkg-config` e `vcpkg` (só o `build.rs`; nada disso entra no binário). `cargo tree -e normal,build`:

```
calculadora-rtc-rs v0.1.0
└── rusqlite v0.44.0
    ├── bitflags v2.13.2
    ├── fallible-iterator v0.3.0
    ├── fallible-streaming-iterator v0.1.9
    ├── libsqlite3-sys v0.41.0
    │   [build-dependencies]
    │   ├── cc v1.15.0 (find-msvc-tools v0.1.18, shlex v2.0.1)
    │   ├── pkg-config v0.3.34
    │   └── vcpkg v0.2.15
    └── smallvec v1.16.6
```

Nenhuma outra feature (sem `load_extension`, `hooks`, `trace`, `serde_json`, `chrono`...).

**Como o banco é aberto.**
- `SQLITE_OPEN_READ_ONLY` + `SQLITE_OPEN_URI` + `SQLITE_OPEN_NO_MUTEX`, URI `file:<caminho>?mode=ro`, mais `&immutable=1` quando `RTC_IMMUTABLE=1` (arquivo em volume só de leitura). Caminho em `RTC_DB` (ou `--db`).
- Uma conexão por thread de trabalho (`thread_local!`), aberta na primeira consulta daquela thread. Nenhum `PRAGMA` é executado (nem `optimize`, `journal_mode`, `foreign_keys`...): nada escreve no arquivo.
- Datas ligadas sempre como texto `AAAA-MM-DD`, ids e `Long` como inteiro, nulo como `NULL`. SQL copiado do apêndice A de `camada-de-dados.md`; onde o Java usa JPQL, o SQL derivado da seção 7.
- Sem cache de resultado: cada requisição consulta o banco. Sem instruções preparadas guardadas (`prepare`, não `prepare_cached`).

**`REAL` sem `f64`.** Nas consultas, toda coluna `REAL` sai como `CAST(col AS TEXT)` na lista do SELECT (não muda o plano). O SQLite escreve o `double` com 15 dígitos (`%!.15g`); sem os zeros finais é a representação mais curta que faz ida e volta, a mesma que `BigDecimal.valueOf(double)` (`Double.toString`) usa. `src/dados/real.rs` reescreve esse texto como o `Double.toString` do Java (forma plana de 10^-3 a 10^7 com pelo menos uma casa, `d.dddE±n` fora disso) e entrega a `Decimal::parse`: `0.9`, `60.0`, `0.0`, `100.0`, `3.285`. Limite: um `double` que exigisse 16 ou 17 dígitos sairia arredondado. O teste `reais_do_banco_fazem_ida_e_volta` confere as 7 colunas `REAL` da base de referência (valores que não fazem a ida e volta, `|x| >= 1e7` ou `|x| < 1e-3` reprovam).

**Opções de compilação (`LIBSQLITE3_FLAGS`).** Definidas em `scripts/sqlite-flags.sh` (variável `RTC_SQLITE_FLAGS`), lidas por `scripts/vm-build.sh`. O `build.rs` da crate aceita `-DNOME`, `-UNOME` ou `SQLITE_NOME`; os `-D` padrão dela vêm antes e os nossos depois, então o `-U` tira o que ela liga.
- Saem: FTS3, FTS5, RTREE, DBSTAT, JSON, SOUNDEX, COLUMN_METADATA, API_ARMOR, `load_extension` (`OMIT_LOAD_EXTENSION`), cache compartilhado, APIs obsoletas, UTF-16, `progress_handler`, `trace`, autorização, `sqlite3_complete`, variáveis TCL, `get_table`, I/O incremental de blob; `THREADSAFE=2` (uma conexão por thread, sem mutex global), `DEFAULT_MEMSTATUS=0` e `DQS=0` (aspas duplas nunca viram texto).
- **Ficam** (mudariam o plano ou a leitura do `.db`): `ANALYZE` (o `.db` traz `sqlite_stat1`), `STAT4` (traz `sqlite_stat4`), índice automático (os `LEFT JOIN` em `PERCENTUAL_REDUCAO` não têm índice em `PERE_CLTR_ID`), as otimizações de `OR`, `LIKE`, `BETWEEN`, nivelamento de subconsulta, gatilhos e visões.
- Não funciona no amalgamation 3.55: `OMIT_ALTERTABLE`, `OMIT_VACUUM`, `OMIT_REINDEX`, `OMIT_ATTACH` (símbolos indefinidos na ligação).
- O teste de paridade roda **com** estas opções (é o SQLite que vai para produção).

**Prova.** `tests/dados_abertos_paridade.rs`: 413 de 413 casos de `corpus/dados-abertos/` idênticos (status, cabeçalhos, corpo byte a byte). Um SQLite 3.55.0 reduzido reproduz a ordem do Java real, que o Python 3.53.4 já reproduzia (`scripts/comparar-db-corpus.py`).

**Servidor das rotas.** `src/main.rs` sobe o servidor HTTP próprio na porta `RTC_PORT` (padrão 8080), `RTC_BIND` (padrão `0.0.0.0`), `RTC_WORKERS` (padrão 4); `--version` imprime a versão e sai. O prefixo de contexto `/api` faz parte do padrão de cada rota (`/api/calculadora/dados-abertos/...` e `/api/calculadora/observabilidade/erros`).

## Perfil de release

`opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`. Alvo: `x86_64-unknown-linux-musl` (estático, imagem `scratch`).

## Compilação

Não há Rust no Mac. Tudo compila e testa na VM de build (`scripts/vm-build.sh`, `-j 3`).

## Tamanho do binário

| Data | Conteúdo | Tamanho (musl, release) |
|---|---|---|
| 18/12/2026 | dados abertos: servidor HTTP + 33 rotas + SQLite (`rusqlite` bundled) **com as opções reduzidas** de `scripts/sqlite-flags.sh` | **1.375.104 bytes** (1,31 MiB; +993.480 sobre a fundação) |
| 18/12/2026 | o mesmo, com o SQLite nas opções padrão da crate (FTS, RTREE, JSON, `load_extension`...) | 1.770.176 bytes (1,69 MiB; a redução economiza 395.072 bytes, 22%) |
| 18/12/2026 | JSON usado por um `main` experimental (não commitado) | 393.976 bytes (+12.352) |
| 18/12/2026 | fundação: `main` só imprime a versão, módulo `decimal` ainda não usado pelo binário | 381.624 bytes (cerca de 373 KiB) |

As duas primeiras linhas (dados abertos) somam o HTTP, o JSON, o motor de consultas e o SQLite C; a linha de base abaixo é a da `std` do Rust com `println!`; vai crescer com o motor, o JSON e o HTTP. O módulo `decimal` não aparece no número acima porque o `main` não o chama (o LTO descarta o código morto).

## HTTP (`src/http/`)

**Decisão.** Servidor HTTP/1.1 próprio, zero dependências, sem `unsafe`, sem TLS (o Caddy termina TLS na frente). Cerca de 700 linhas em `request.rs`, `response.rs`, `router.rs` e `server.rs`; testes em `tests.rs` (26 testes sobre loopback com porta efêmera, cliente com `TcpStream`). Exemplo em `examples/http_demo.rs`.

**Modelo.** Pool fixo de `workers` threads (padrão 4); cada thread faz `accept` no mesmo listener e atende uma conexão por vez, com keep-alive. Escolha deliberada: simples, sem fila nem canal. Consequência: no máximo `workers` conexões atendidas ao mesmo tempo, e uma conexão keep-alive ociosa ocupa uma thread até `idle_timeout`. Aceitável atrás do Caddy (poucas conexões longas); se isso mudar, subir `workers`. Parada: `Server::run(&AtomicBool)` bloqueia e volta quando a flag vira `true` (acorda os workers com conexões vazias); sem tratamento de sinal. Handler é `fn(&S, &Request) -> Response` com estado em `Arc<S>`; handler não pode dar pânico (o release usa `panic = "abort"`).

**Limites (padrões de `Config`).**

| Limite | Padrão | Estouro |
|---|---|---|
| Corpo (`Content-Length` ou soma dos chunks) | 1 MiB | 413 (sem ler o corpo; fecha a conexão) |
| Linha de requisição | 8 KiB | 414 |
| Linha + cabeçalhos | 16 KiB | 431 |
| Quantidade de cabeçalhos | 64 | 431 |
| Prazo total dos cabeçalhos (a partir do 1º byte) | 10 s | 408 e fecha |
| Prazo total do corpo | 30 s | 408 e fecha |
| Espera pela próxima requisição (keep-alive) | 5 s | fecha em silêncio |
| Escrita | 10 s | fecha |
| Requisições por conexão | 1000 | `Connection: close` na última |

Os prazos são totais (não por leitura), então gotejar um byte por vez (slowloris) não segura a thread além do prazo.

**Protocolo.**
- Aceita HTTP/1.1 e 1.0 (1.0 fecha por padrão); outra versão `HTTP/x` = 505; método fora de GET/HEAD/POST/PUT/DELETE/PATCH/OPTIONS = 501.
- Estrito: LF puro, obs-fold, espaço antes de `:`, controle em cabeçalho, byte fora de ASCII imprimível no alvo, `%` malformado, UTF-8 inválido e `%00` = 400. HTTP/1.1 sem `Host` ou com dois = 400.
- Corpo: só existe com `Content-Length` (sem ele, corpo vazio; não se devolve 411). `Transfer-Encoding: chunked` é aceito (extensões e trailers ignorados, mesmo limite de corpo); outro `Transfer-Encoding` = 501. `Content-Length` junto com `Transfer-Encoding`, ou dois `Content-Length` diferentes = 400 (contrabando de requisição).
- `Expect: 100-continue` responde `100 Continue` antes de ler o corpo (se o corpo ainda não chegou e cabe no limite); outros valores de `Expect` = 417.
- `HEAD` usa as rotas de GET, devolve `Content-Length` e não manda corpo. 204, 304 e 1xx saem sem `Content-Length` e sem corpo.
- Resposta: sempre `HTTP/1.1`, cabeçalhos do handler na ordem de inserção, depois `Date`, `Content-Length` e, se for fechar, `Connection: close`. O servidor ignora `Content-Length`, `Transfer-Encoding` e `Connection` vindos do handler e troca CR/LF/NUL por espaço nos nomes e valores. Sem compressão.
- Erros gerados pelo servidor (400, 408, 413, 414, 431, 501, 505) saem com corpo vazio e `Connection: close`; o fechamento é elegante (desliga a escrita e descarta o que o cliente ainda mandar por até 300 ms) para o RST não engolir a resposta.

**Roteamento.** `Router::route(Method, "/a/{x}/b", handler)`. Caminho decodificado por segmento (`%2F` não separa segmento; `.` e `..` não são normalizados: viram segmentos comuns, o servidor só roteia). Variável não casa segmento vazio; barra final é ignorada. Precedência entre padrões que casam e têm o método: menos variáveis primeiro; empate, literal mais à esquerda (`/cbs-ibs/class-trib/{c}` vence `/cbs-ibs/{s}/{c}`; `nbs` vence `{idSituacaoTributaria}`). Caminho com rota mas método errado = 405 com `Allow` (inclui `HEAD` quando há `GET`); sem rota = 404. `on_not_found` e `on_method_not_allowed` permitem escolher o corpo (o servidor acrescenta `Allow`). Rota duplicada derruba a partida.

**Tamanho medido (18/12/2026, musl, release com LTO/`opt-level=z`/`strip`).** `main` temporário que sobe o servidor com uma rota: **471.848 bytes** (cerca de 461 KiB), contra 381.624 da linha de base: o HTTP custa cerca de **90 KB**. Não ficou commitado.

**Fora de propósito.** TLS, HTTP/2, compressão, `Range`, `OPTIONS`/CORS automático, `Trailer` na resposta, resposta chunked, pipeline concorrente (as requisições de uma conexão são atendidas em ordem), tratamento de sinais, corpo dos erros do servidor.
