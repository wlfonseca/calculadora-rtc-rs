# Decisões de projeto

## Dependências

**Nenhuma** (`[dependencies]` vazio). Justificativa, item a item:

- **Inteiro grande**: implementação própria (`src/decimal/mag.rs`, cerca de 250 linhas: soma, subtração, multiplicação escolar, divisão de Knuth D, potências de 10 e texto decimal). O motor só precisa dessas operações; `num-bigint` traria `num-traits`, `num-integer` e código de bit a bit, genéricos e de números aleatórios que o linker até removeria, mas com mais superfície e tempo de compilação. A divisão é validada por testes de identidade `q*v + r = u` com números de até 9 limbs e contra `u128`.
- **JSON**: leitor/escritor próprio em `src/json/` (ver a seção JSON abaixo). Sem `serde_json`.
- **HTTP**: ainda não decidido. Previsto servidor HTTP/1.1 mínimo sobre `std::net` com pool de threads (sem `tokio`, `axum`, `hyper` nem `reqwest`); `tiny_http` fica como alternativa se o servidor próprio ficar caro de manter.
- **Ponto flutuante**: proibido (`f64`/`f32` não aparecem no código).

## JSON

**Decisão**: módulo próprio `src/json/` (cerca de 400 linhas, sem dependências, sem `f64`). Enum `Json` (`Null`, `Bool`, `Num(String)`, `Str`, `Arr`, `Obj(Vec<(String, Json)>)`), `parse(&str)`, `to_string_compact()` e um construtor de objeto com dois modos de nulo (`Omit`, que é o `NON_NULL` do Jackson, e `Write`).

**Motivo**: o formato é fechado e os números precisam ser texto (o leitor nunca os passa por ponto flutuante; `0.10` mantém o zero, `-0` e `1E-8` saem como entraram) e, na saída, `Decimal::to_string()` imita o `BigDecimal.toString()` do Java (`0E-8`). `serde_json` obrigaria a contornar `f64` com `arbitrary_precision` e traz `serde`, `itoa`, `ryu` e `memchr`.

**Regras**:
- Escape de string igual ao `JsonStringEncoder` do Jackson: `"` `\` e controles abaixo de 0x20 (`\b \t \n \f \r`, o resto `\u00XX` com hexadecimais maiúsculos); `/`, DEL (0x7f), U+2028 e não ASCII saem crus.
- O leitor aceita a gramática estrita de JSON (sem zeros à esquerda, sem `+`, sem vírgula final, sem BOM), preserva ordem e chaves duplicadas (`get` devolve a primeira), rejeita aninhamento acima de 512 níveis e erra com posição (deslocamento, linha e coluna). Substitutos \uD800-\uDFFF soltos são rejeitados (não existem em `String` do Rust; o Jackson os aceitaria e trocaria na saída).
- `to_string_indented(n)` existe só para reproduzir os `request.json` do corpus, escritos à mão com `"k": v` e indentação de 2 espaços (52 arquivos) ou 4 (1 arquivo), com ou sem `\n` final (33 têm). Os `response.json`, escritos pelo Jackson, são compactos e sem `\n` final.

**Prova**: `tests/json_corpus.rs` faz parse e reescrita dos 53 `response.json` (compacto, idênticos byte a byte) e dos 53 `request.json` (indentado, idênticos descontando o `\n` final opcional).

**Custo medido** (musl, release, `main` experimental lendo stdin, `parse` e `to_string_compact`, não commitado): 393.976 bytes contra 381.624 da base, ou seja, cerca de 12 KiB.

## Perfil de release

`opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`. Alvo: `x86_64-unknown-linux-musl` (estático, imagem `scratch`).

## Compilação

Não há Rust no Mac. Tudo compila e testa na VM de build (`scripts/vm-build.sh`, `-j 3`).

## Tamanho do binário

| Data | Conteúdo | Tamanho (musl, release) |
|---|---|---|
| 18/12/2026 | JSON usado por um `main` experimental (não commitado) | 393.976 bytes (+12.352) |
| 18/12/2026 | fundação: `main` só imprime a versão, módulo `decimal` ainda não usado pelo binário | 381.624 bytes (cerca de 373 KiB) |

Esse valor é a linha de base da `std` do Rust com `println!`; vai crescer com o motor, o JSON e o HTTP. O módulo `decimal` não aparece no número acima porque o `main` não o chama (o LTO descarta o código morto).
