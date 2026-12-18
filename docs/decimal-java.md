# `Decimal` versus `java.math.BigDecimal`

Implementação: `src/decimal/mod.rs` (tipo) e `src/decimal/mag.rs` (inteiro sem sinal). Testes: `src/decimal/tests.rs` (22 testes).

Legenda da confirmação:

- **DOC**: confirmado por documento do projeto que registra execução no serviço Java real (v1.6.1) ou leitura do código.
- **JAVADOC**: regra da especificação do `BigDecimal` (Javadoc/OpenJDK 21), conhecimento do autor, **sem** execução do Java nesta etapa.
- **PENDENTE**: não confirmado; ver o fim do documento.

| # | Regra implementada | Confirmação |
|---|---|---|
| 1 | Representação: inteiro sem escala + `scale` (`i32`); zero nunca tem sinal. | JAVADOC |
| 2 | `parse`: sinal opcional, dígitos com no máximo um `.`, expoente `E[+-]n` opcional. Escala = casas decimais menos o expoente (`1E-8` tem escala 8; `0.50` tem escala 2; `1E3` tem escala -3). `.5` e `5.` são válidos; vazio, `.`, espaços e `1e` dão erro. | JAVADOC; `0E-8` e `0.50` também em DOC (regras-regime-regular.md, seção 2) |
| 3 | `add` e `subtract`: escala = a maior das duas; exatos. | JAVADOC |
| 4 | `multiply`: exato, escala = soma das escalas, sem arredondar. | DOC (seção 3: `333.33*0.5` = `166.66500000` antes de `setScale`; com os operandos em escala 8 a escala sobe para 9 e depois volta a 8) |
| 5 | `set_scale(n, modo)`: se `n` >= escala, multiplica por 10^(n-escala), sem perda; se menor, divide por 10^(escala-n) e arredonda pelo modo. | JAVADOC; `HALF_EVEN` em DOC (166.665 vira 166.66; 0.005 vira 0.00; 0.015 vira 0.02; 2.005 vira 2.00; 0.0375 vira 0.04) |
| 6 | Modos: `HALF_EVEN` (empate vai para o par), `HALF_UP` (empate para longe do zero), `HALF_DOWN`, `DOWN` (trunca), `UP` (para longe do zero), `FLOOR`, `CEILING`. Em valor negativo, `UP`/`DOWN` e `HALF_*` agem sobre o módulo; `FLOOR`/`CEILING` sobre o sinal. | JAVADOC (`HALF_EVEN` também DOC) |
| 7 | `divide(divisor, escala, modo)`: o resultado tem exatamente a escala pedida, arredondado pelo modo. Divisor zero dá erro (Java: `ArithmeticException`), inclusive `0/0`. | JAVADOC; uso real em DOC (`dividirPorCem` = `divide(100, 8, HALF_EVEN)`) |
| 8 | `divide(divisor, DECIMAL128)`: 34 dígitos significativos, `HALF_EVEN`. Escala preferida = escala do dividendo menos a do divisor; quando o quociente é exato, os zeros à direita são removidos até a escala preferida (`6/2` = `3`; `1/4` = `0.25`; `1.00/2` = `0.50`); quando é inexato, o resultado tem os 34 dígitos (`1/3` = `0.3333333333333333333333333333333333`; `2/3` termina em `...667`). Dividendo zero devolve zero na escala preferida. Se o arredondamento leva a 10^34, reduz um dígito. | JAVADOC; uso real em DOC (JEXL, seção 3: `100/100` = 1, `1-100/100` = 0). A divisão inexata não é observável por HTTP |
| 9 | `strip_trailing_zeros`: remove zeros à direita (a escala pode ficar negativa: `100` vira `1E+2`); zero devolve `BigDecimal.ZERO` com escala 0 (Java 8 em diante). | JAVADOC; uso em `formatarAliquota` (DOC, seção 2) |
| 10 | `move_point_left(n)` / `move_point_right(n)`: `n == 0` devolve o próprio valor; senão muda a escala em `+n` / `-n` e, se ficar negativa, reescala para 0 (multiplicando; sem arredondamento). Logo a escala final é `max(escala ∓ n, 0)`. `n` negativo inverte o sentido. | DOC (seção 2: `movePointRight(2)` dá escala 6 em valor de escala 8, golden `0.050000%` e `0.000000` para zero) |
| 11 | `compare_to` ignora a escala (`2.0` = `2.00`; `0` = `0.000`). | JAVADOC |
| 12 | `equals_scale` (o `equals` do Java): mesmo valor E mesma escala (`2.0` difere de `2.00`; `0` difere de `0.0`). | JAVADOC |
| 13 | `max`/`min`: quando iguais por `compareTo`, devolvem `this`. | JAVADOC |
| 14 | `signum`, `negate` (zero continua sem sinal), `abs`, `precision` (quantidade de dígitos do inteiro sem escala; zero tem precisão 1). | JAVADOC |
| 15 | `to_string()` (`Display`): escala 0 imprime os dígitos. Senão, expoente ajustado = `-escala + (dígitos - 1)`. Notação plana só se `escala > 0` e ajustado >= -6 (com `0.` e zeros à esquerda quando faltam dígitos). Fora disso, científica: primeiro dígito, `.` e o resto (se houver), e `E` seguido do ajustado com `+` quando positivo e omitido se for 0. Exemplos testados: `0E-8`, `0E-7`, `0.000000`, `1E-8`, `9.9E-7`, `0.00000100`, `0.01000000`, `1E+3`, `0E+3`. | DOC (seção 2, observado no Java real: `R$ 0E-8`, `0.01000000` plano, `1E-8`, `9.9E-7`, `0.00000100`, `0.000000`); `1E+3` e `0E+3` JAVADOC |
| 16 | `to_plain_string()`: nunca usa expoente. Escala negativa acrescenta zeros (`1E+3` vira `1000`), exceto zero, que vira `0`. Escala positiva insere o ponto e completa com zeros (`0E-8` vira `0.00000000`). | DOC (`0E-8` → `0.00000000`, seção 3); escala negativa JAVADOC |
| 17 | Sem `f64` em nenhum ponto do tipo. | decisão de projeto |

## Regras sem confirmação por execução

1. **Divisão `DECIMAL128` inexata** (regra 8): só a leitura da especificação. O serviço Java real só a executa em ramos inalcançáveis (`pBio/(1-pBio)` na monofasia), e `100/100` e `pRedutorCompraGov/100` são exatas.
2. **Quociente exato com mais de 34 dígitos significativos** (por exemplo `10^40 / 1`): o port mantém o valor com 34 dígitos e escala negativa; o Java faz o mesmo pela especificação, mas não foi executado. Fora do alcance de entradas válidas (bases de até 13 inteiros).
3. **Produto com mais de 34 dígitos no JEXL** (`MathContext` do `JexlArithmetic`): a seção 3 do documento do regime regular já registra como não provado; o `Decimal::multiply` é sempre exato, o que só difere do Java nesse caso (a decidir quando o avaliador de expressões for escrito).
4. **Escalas extremas** (próximas de `i32::MAX`/`MIN`): o Java lança `ArithmeticException` no estouro; o port não verifica (as entradas do serviço limitam as casas).
5. `HALF_DOWN`, `UP`, `DOWN`, `FLOOR` e `CEILING` não aparecem nos motores; foram implementados e testados só pela especificação.
6. `max`/`min` com iguais devolvendo `this` e `precision` de zero: JAVADOC, sem execução.
