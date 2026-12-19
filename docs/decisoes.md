# Decisões de projeto

## Dependências

**Nenhuma** (`[dependencies]` vazio). Justificativa, item a item:

- **Inteiro grande**: implementação própria (`src/decimal/mag.rs`, cerca de 250 linhas: soma, subtração, multiplicação escolar, divisão de Knuth D, potências de 10 e texto decimal). O motor só precisa dessas operações; `num-bigint` traria `num-traits`, `num-integer` e código de bit a bit, genéricos e de números aleatórios que o linker até removeria, mas com mais superfície e tempo de compilação. A divisão é validada por testes de identidade `q*v + r = u` com números de até 9 limbs e contra `u128`.
- **JSON**: ainda não decidido, será tratado quando o HTTP entrar. A tendência é um leitor/escritor próprio, pequeno, porque o formato das mensagens é fechado e os números precisam ser lidos como texto (sem passar por `f64`) e escritos exatamente como o Java escreve; `serde_json` obrigaria a contornar `f64` com `arbitrary_precision` e traz `serde`, `itoa`, `ryu` e `memchr`.
- **HTTP**: ainda não decidido. Previsto servidor HTTP/1.1 mínimo sobre `std::net` com pool de threads (sem `tokio`, `axum`, `hyper` nem `reqwest`); `tiny_http` fica como alternativa se o servidor próprio ficar caro de manter.
- **Ponto flutuante**: proibido (`f64`/`f32` não aparecem no código).

## Perfil de release

`opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`. Alvo: `x86_64-unknown-linux-musl` (estático, imagem `scratch`).

## Compilação

Não há Rust no Mac. Tudo compila e testa na VM de build (`scripts/vm-build.sh`, `-j 3`).

## Tamanho do binário

| Data | Conteúdo | Tamanho (musl, release) |
|---|---|---|
| 18/12/2026 | fundação: `main` só imprime a versão, módulo `decimal` ainda não usado pelo binário | 381.624 bytes (cerca de 373 KiB) |

Esse valor é a linha de base da `std` do Rust com `println!`; vai crescer com o motor, o JSON e o HTTP. O módulo `decimal` não aparece no número acima porque o `main` não o chama (o LTO descarta o código morto).
