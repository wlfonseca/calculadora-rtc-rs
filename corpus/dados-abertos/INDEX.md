# Corpus de paridade: dados abertos e erros (regime regular)

Gerado por `GET` real contra o serviço Java em produção (`deploy-nfse-prod-a-1`, via `RTC_REGULAR_URL`, rede interna, Node 22, `accept: application/json`), uma chamada por vez com pausa de 150 ms. Versão do serviço: app 1.6.1, banco V0059 (`/versao`).
Cada pasta tem `request.json` (método, rota, query e URL), `rota.txt` (rota sem query), `response.json` (corpo exato, já descomprimido; vazio quando o serviço responde sem corpo), `meta.json` (status, bytes, sha256 do corpo, cabeçalhos relevantes, todos os cabeçalhos e se é determinístico).
Todo o conjunto foi consultado duas vezes: os corpos são idênticos, exceto o campo `timestamp` dos erros `ProblemDetail` (marcados como não determinísticos) e o cabeçalho `date`. Os cabeçalhos (exceto `date`) foram idênticos nas duas rodadas.
`/dfe/grupos` sem `data` (r27__sem-data) usa `LocalDate.now()` do servidor e entra como não determinístico por definição (consultado em 2026-12-18).
Rotas numeradas conforme `docs/camada-de-dados.md` seção 4; `r34` é `GET /api/calculadora/observabilidade/erros` (catálogo completo REG/CAL/VAL mais códigos inexistentes); `r00` é rota inexistente. Nomes de pasta são únicos sem diferenciar maiúsculas (macOS).

Total: 413 casos, 5.73 MiB de corpos (maior: 730495 bytes). Status: 200: 231, 400: 127, 404: 43, 422: 4, 500: 8.

| rota | casos |
|---|---|
| r00 | 1 |
| r01 | 1 |
| r02 | 6 |
| r03 | 13 |
| r04 | 10 |
| r05 | 8 |
| r06 | 11 |
| r07 | 10 |
| r08 | 12 |
| r09 | 16 |
| r10 | 14 |
| r11 | 8 |
| r12 | 17 |
| r13 | 8 |
| r14 | 15 |
| r15 | 14 |
| r16 | 14 |
| r17 | 14 |
| r18 | 18 |
| r19 | 8 |
| r20 | 18 |
| r21 | 8 |
| r22 | 16 |
| r23 | 8 |
| r24 | 8 |
| r25 | 13 |
| r26 | 13 |
| r27 | 7 |
| r28 | 12 |
| r29 | 14 |
| r30 | 2 |
| r31 | 2 |
| r32 | 2 |
| r33 | 2 |
| r34 | 70 |

| nome | URL | status | bytes | cache-control | x-warning-dados-simulados | determinístico |
|---|---|---|---|---|---|---|
| r00__rota-inexistente | `/api/calculadora/dados-abertos/xyz` | 404 | 164 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r01__tipico | `/api/calculadora/dados-abertos/ufs` | 200 | 1310 | max-age=3600, public | - | sim |
| r02__df | `/api/calculadora/dados-abertos/ufs/municipios?siglaUf=DF` | 200 | 39 | max-age=3600, public | - | sim |
| r02__inexistente | `/api/calculadora/dados-abertos/ufs/municipios?siglaUf=XX` | 200 | 2 | max-age=3600, public | - | sim |
| r02__minuscula | `/api/calculadora/dados-abertos/ufs/municipios?siglaUf=rs` | 200 | 20571 | max-age=3600, public | - | sim |
| r02__rs | `/api/calculadora/dados-abertos/ufs/municipios?siglaUf=RS` | 200 | 20571 | max-age=3600, public | - | sim |
| r02__sem-sigla | `/api/calculadora/dados-abertos/ufs/municipios` | 400 | 172 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r02__sp | `/api/calculadora/dados-abertos/ufs/municipios?siglaUf=SP` | 200 | 25849 | max-age=3600, public | - | sim |
| r03__data-2025-12-31 | `/api/calculadora/dados-abertos/situacoes-tributarias/cbs-ibs?data=2025-12-31` | 200 | 2 | max-age=3600, public | - | sim |
| r03__data-2026-01-01 | `/api/calculadora/dados-abertos/situacoes-tributarias/cbs-ibs?data=2026-01-01` | 200 | 19514 | max-age=3600, public | - | sim |
| r03__data-2026-12-18 | `/api/calculadora/dados-abertos/situacoes-tributarias/cbs-ibs?data=2026-12-18` | 200 | 19514 | max-age=3600, public | - | sim |
| r03__data-2027-01-01 | `/api/calculadora/dados-abertos/situacoes-tributarias/cbs-ibs?data=2027-01-01` | 200 | 19514 | max-age=3600, public | - | sim |
| r03__data-formato-br | `/api/calculadora/dados-abertos/situacoes-tributarias/cbs-ibs?data=01%2F01%2F2027` | 400 | 282 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r03__data-invalida | `/api/calculadora/dados-abertos/situacoes-tributarias/cbs-ibs?data=2026-99-99` | 400 | 282 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r03__data-vazia | `/api/calculadora/dados-abertos/situacoes-tributarias/cbs-ibs?data=` | 400 | 184 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r03__dfe-NFE | `/api/calculadora/dados-abertos/situacoes-tributarias/cbs-ibs?siglaDfe=NFE&data=2026-12-18` | 200 | 11366 | max-age=3600, public | - | sim |
| r03__dfe-NFSE | `/api/calculadora/dados-abertos/situacoes-tributarias/cbs-ibs?siglaDfe=NFSE&data=2026-12-18` | 200 | 9281 | max-age=3600, public | - | sim |
| r03__dfe-XXX | `/api/calculadora/dados-abertos/situacoes-tributarias/cbs-ibs?siglaDfe=XXX&data=2026-12-18` | 422 | 267 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r03__dfe-nf-e | `/api/calculadora/dados-abertos/situacoes-tributarias/cbs-ibs?siglaDfe=nf-e&data=2026-12-18` | 200 | 11366 | max-age=3600, public | - | sim |
| r03__dfe-vazia | `/api/calculadora/dados-abertos/situacoes-tributarias/cbs-ibs?siglaDfe=&data=2026-12-18` | 200 | 19514 | max-age=3600, public | - | sim |
| r03__sem-data | `/api/calculadora/dados-abertos/situacoes-tributarias/cbs-ibs` | 400 | 184 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r04__data-2025-12-31 | `/api/calculadora/dados-abertos/situacoes-tributarias/is?data=2025-12-31` | 200 | 2 | max-age=3600, public | - | sim |
| r04__data-2026-01-01 | `/api/calculadora/dados-abertos/situacoes-tributarias/is?data=2026-01-01` | 200 | 2 | max-age=3600, public | - | sim |
| r04__data-2026-12-18 | `/api/calculadora/dados-abertos/situacoes-tributarias/is?data=2026-12-18` | 200 | 2 | max-age=3600, public | - | sim |
| r04__data-2027-01-01 | `/api/calculadora/dados-abertos/situacoes-tributarias/is?data=2027-01-01` | 200 | 3705 | max-age=3600, public | - | sim |
| r04__data-formato-br | `/api/calculadora/dados-abertos/situacoes-tributarias/is?data=01%2F01%2F2027` | 400 | 277 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r04__data-invalida | `/api/calculadora/dados-abertos/situacoes-tributarias/is?data=2026-99-99` | 400 | 277 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r04__data-vazia | `/api/calculadora/dados-abertos/situacoes-tributarias/is?data=` | 400 | 179 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r04__dfe-NFE | `/api/calculadora/dados-abertos/situacoes-tributarias/is?siglaDfe=NFE&data=2027-01-01` | 200 | 3705 | max-age=3600, public | - | sim |
| r04__dfe-XXX | `/api/calculadora/dados-abertos/situacoes-tributarias/is?siglaDfe=XXX&data=2027-01-01` | 422 | 262 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r04__sem-data | `/api/calculadora/dados-abertos/situacoes-tributarias/is` | 400 | 179 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r05__data-2025-12-31 | `/api/calculadora/dados-abertos/situacoes-tributarias/imposto-seletivo?data=2025-12-31` | 200 | 2 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r05__data-2026-01-01 | `/api/calculadora/dados-abertos/situacoes-tributarias/imposto-seletivo?data=2026-01-01` | 200 | 2 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r05__data-2026-12-18 | `/api/calculadora/dados-abertos/situacoes-tributarias/imposto-seletivo?data=2026-12-18` | 200 | 2 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r05__data-2027-01-01 | `/api/calculadora/dados-abertos/situacoes-tributarias/imposto-seletivo?data=2027-01-01` | 200 | 396 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r05__data-formato-br | `/api/calculadora/dados-abertos/situacoes-tributarias/imposto-seletivo?data=01%2F01%2F2027` | 400 | 291 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r05__data-invalida | `/api/calculadora/dados-abertos/situacoes-tributarias/imposto-seletivo?data=2026-99-99` | 400 | 291 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r05__data-vazia | `/api/calculadora/dados-abertos/situacoes-tributarias/imposto-seletivo?data=` | 400 | 193 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r05__sem-data | `/api/calculadora/dados-abertos/situacoes-tributarias/imposto-seletivo` | 400 | 193 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r06__id-1-2025 | `/api/calculadora/dados-abertos/classificacoes-tributarias/1?data=2025-12-31` | 200 | 2 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r06__id-1-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/1?data=2026-12-18` | 200 | 4008 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r06__id-1-2027 | `/api/calculadora/dados-abertos/classificacoes-tributarias/1?data=2027-01-01` | 200 | 4008 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r06__id-10-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/10?data=2026-12-18` | 200 | 831 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r06__id-2-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/2?data=2026-12-18` | 200 | 1448 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r06__id-3-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/3?data=2026-12-18` | 200 | 3167 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r06__id-4-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/4?data=2026-12-18` | 200 | 39891 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r06__id-5-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/5?data=2026-12-18` | 200 | 2 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r06__id-inexistente | `/api/calculadora/dados-abertos/classificacoes-tributarias/999999?data=2026-12-18` | 200 | 2 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r06__id-nao-numerico | `/api/calculadora/dados-abertos/classificacoes-tributarias/abc?data=2026-12-18` | 400 | 292 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r06__sem-data | `/api/calculadora/dados-abertos/classificacoes-tributarias/1` | 400 | 183 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r07__cst-000-2025 | `/api/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo/000?data=2025-12-31` | 200 | 2 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r07__cst-000-2026-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo/000?data=2026-01-01` | 200 | 2 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r07__cst-000-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo/000?data=2026-12-18` | 200 | 2 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r07__cst-000-2027-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo/000?data=2027-01-01` | 200 | 5510 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r07__cst-999-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo/999?data=2026-12-18` | 200 | 2 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r07__cst-abc-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo/abc?data=2026-12-18` | 200 | 2 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r07__data-formato-br | `/api/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo/000?data=01%2F01%2F2027` | 400 | 300 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r07__data-invalida | `/api/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo/000?data=2026-99-99` | 400 | 300 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r07__data-vazia | `/api/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo/000?data=` | 400 | 202 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r07__sem-data | `/api/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo/000` | 400 | 202 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r08__cst-000-2025 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/000?data=2025-12-31` | 200 | 2 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r08__cst-000-2026-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/000?data=2026-01-01` | 200 | 4008 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r08__cst-000-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/000?data=2026-12-18` | 200 | 4008 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r08__cst-000-2027-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/000?data=2027-01-01` | 200 | 4008 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r08__cst-010-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/010?data=2026-12-18` | 200 | 1448 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r08__cst-200-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/200?data=2026-12-18` | 200 | 39891 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r08__cst-999-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/999?data=2026-12-18` | 200 | 2 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r08__cst-abc-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/abc?data=2026-12-18` | 200 | 2 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r08__data-formato-br | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/000?data=01%2F01%2F2027` | 400 | 291 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r08__data-invalida | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/000?data=2026-99-99` | 400 | 291 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r08__data-vazia | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/000?data=` | 400 | 193 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r08__sem-data | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/000` | 400 | 193 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r09__cc-000001-2025-12-31 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/000001?data=2025-12-31` | 404 | 390 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r09__cc-000001-2026-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/000001?data=2026-01-01` | 200 | 1780 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r09__cc-000001-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/000001?data=2026-12-18` | 200 | 1780 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r09__cc-000001-2027-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/000001?data=2027-01-01` | 200 | 1780 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r09__cc-010001-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/010001?data=2026-12-18` | 200 | 896 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r09__cc-010001-2027-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/010001?data=2027-01-01` | 200 | 896 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r09__cc-200001-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/200001?data=2026-12-18` | 200 | 1046 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r09__cc-200001-2027-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/200001?data=2027-01-01` | 200 | 1046 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r09__cc-999999-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/999999?data=2026-12-18` | 404 | 390 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r09__cc-999999-2027-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/999999?data=2027-01-01` | 404 | 390 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r09__cc-abc-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/abc?data=2026-12-18` | 404 | 384 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r09__cc-abc-2027-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/abc?data=2027-01-01` | 404 | 384 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r09__data-formato-br | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/000001?data=01%2F01%2F2027` | 400 | 305 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r09__data-invalida | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/000001?data=2026-99-99` | 400 | 305 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r09__data-vazia | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/000001?data=` | 400 | 207 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r09__sem-data | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/000001` | 400 | 207 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r10__cc-000001-2025-12-31 | `/api/calculadora/dados-abertos/classificacoes-tributarias/is/class-trib/000001?data=2025-12-31` | 404 | 378 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r10__cc-000001-2026-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/is/class-trib/000001?data=2026-01-01` | 404 | 378 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r10__cc-000001-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/is/class-trib/000001?data=2026-12-18` | 404 | 378 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r10__cc-000001-2027-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/is/class-trib/000001?data=2027-01-01` | 200 | 550 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r10__cc-000002-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/is/class-trib/000002?data=2026-12-18` | 404 | 378 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r10__cc-000002-2027-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/is/class-trib/000002?data=2027-01-01` | 200 | 536 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r10__cc-999999-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/is/class-trib/999999?data=2026-12-18` | 404 | 378 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r10__cc-999999-2027-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/is/class-trib/999999?data=2027-01-01` | 404 | 378 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r10__cc-abc-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/is/class-trib/abc?data=2026-12-18` | 404 | 372 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r10__cc-abc-2027-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/is/class-trib/abc?data=2027-01-01` | 404 | 372 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r10__data-formato-br | `/api/calculadora/dados-abertos/classificacoes-tributarias/is/class-trib/000001?data=01%2F01%2F2027` | 400 | 300 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r10__data-invalida | `/api/calculadora/dados-abertos/classificacoes-tributarias/is/class-trib/000001?data=2026-99-99` | 400 | 300 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r10__data-vazia | `/api/calculadora/dados-abertos/classificacoes-tributarias/is/class-trib/000001?data=` | 400 | 202 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r10__sem-data | `/api/calculadora/dados-abertos/classificacoes-tributarias/is/class-trib/000001` | 400 | 202 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r11__data-2025-12-31 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs?data=2025-12-31` | 200 | 2 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r11__data-2026-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs?data=2026-01-01` | 200 | 143549 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r11__data-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs?data=2026-12-18` | 200 | 141302 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r11__data-2027-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs?data=2027-01-01` | 200 | 141302 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r11__data-formato-br | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs?data=01%2F01%2F2027` | 400 | 287 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r11__data-invalida | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs?data=2026-99-99` | 400 | 287 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r11__data-vazia | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs?data=` | 400 | 189 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r11__sem-data | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs` | 400 | 189 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r12__adquirente-57 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/por-atores?adquirente=57&data=2026-12-18` | 200 | 102882 | max-age=3600, public | - | sim |
| r12__adquirente-nao-numerico | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/por-atores?adquirente=x&data=2026-12-18` | 400 | 295 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r12__ambos | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/por-atores?fornecedor=22&adquirente=57&data=2026-12-18` | 200 | 66597 | max-age=3600, public | - | sim |
| r12__data-2025-12-31 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/por-atores?data=2025-12-31` | 200 | 2 | max-age=3600, public | - | sim |
| r12__data-2026-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/por-atores?data=2026-01-01` | 200 | 143549 | max-age=3600, public | - | sim |
| r12__data-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/por-atores?data=2026-12-18` | 200 | 141302 | max-age=3600, public | - | sim |
| r12__data-2027-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/por-atores?data=2027-01-01` | 200 | 141302 | max-age=3600, public | - | sim |
| r12__data-formato-br | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/por-atores?data=01%2F01%2F2027` | 400 | 298 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r12__data-invalida | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/por-atores?data=2026-99-99` | 400 | 298 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r12__data-vazia | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/por-atores?data=` | 400 | 200 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r12__dfe-NFE | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/por-atores?siglaDfe=NFE&data=2026-12-18` | 200 | 88190 | max-age=3600, public | - | sim |
| r12__dfe-NFSE-fornecedor-14 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/por-atores?siglaDfe=NFSE&fornecedor=14&data=2026-12-18` | 200 | 40180 | max-age=3600, public | - | sim |
| r12__dfe-XXX | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/por-atores?siglaDfe=XXX&data=2026-12-18` | 200 | 2 | max-age=3600, public | - | sim |
| r12__fornecedor-22 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/por-atores?fornecedor=22&data=2026-12-18` | 200 | 86293 | max-age=3600, public | - | sim |
| r12__fornecedor-inexistente | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/por-atores?fornecedor=999999&data=2026-12-18` | 200 | 86293 | max-age=3600, public | - | sim |
| r12__fornecedor-nao-numerico | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/por-atores?fornecedor=x&data=2026-12-18` | 400 | 295 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r12__sem-data | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/por-atores` | 400 | 200 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r13__data-2025-12-31 | `/api/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo?data=2025-12-31` | 200 | 2 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r13__data-2026-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo?data=2026-01-01` | 200 | 2 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r13__data-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo?data=2026-12-18` | 200 | 2 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r13__data-2027-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo?data=2027-01-01` | 200 | 16533 | no-cache, no-store, max-age=0, must-revalidate | 1 | sim |
| r13__data-formato-br | `/api/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo?data=01%2F01%2F2027` | 400 | 296 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r13__data-invalida | `/api/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo?data=2026-99-99` | 400 | 296 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r13__data-vazia | `/api/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo?data=` | 400 | 198 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r13__sem-data | `/api/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo` | 400 | 198 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r14__data-formato-br | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs?nbs=101011100&data=01%2F01%2F2027` | 400 | 283 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r14__data-invalida | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs?nbs=101011100&data=2026-99-99` | 400 | 283 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r14__data-vazia | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs?nbs=101011100&data=` | 400 | 185 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r14__nbs-101011100-2025-12-31 | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs?nbs=101011100&data=2025-12-31` | 404 | 293 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r14__nbs-101011100-2026-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs?nbs=101011100&data=2026-01-01` | 200 | 703 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r14__nbs-101011100-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs?nbs=101011100&data=2026-12-18` | 200 | 703 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r14__nbs-101011100-2027-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs?nbs=101011100&data=2027-01-01` | 200 | 703 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r14__nbs-abc | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs?nbs=abc&data=2026-12-18` | 400 | 162 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r14__nbs-curto | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs?nbs=12345&data=2026-12-18` | 400 | 162 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r14__nbs-inexistente | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs?nbs=999999999&data=2026-12-18` | 404 | 293 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r14__nbs-longo | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs?nbs=1234567890&data=2026-12-18` | 400 | 162 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r14__nbs-outra-nbs | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs?nbs=115021000&data=2026-12-18` | 200 | 703 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r14__nbs-vazio | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs?nbs=&data=2026-12-18` | 400 | 162 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r14__sem-data | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs?nbs=101011100` | 400 | 185 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r14__sem-nbs | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs?data=2026-12-18` | 400 | 184 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r15__NFCE-010001-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/NFCE/010001?data=2026-12-18` | 200 | 210 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r15__NFE-000001-2025-12-31 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/NFE/000001?data=2025-12-31` | 404 | 377 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r15__NFE-000001-2026-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/NFE/000001?data=2026-01-01` | 200 | 215 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r15__NFE-000001-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/NFE/000001?data=2026-12-18` | 200 | 215 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r15__NFE-000001-2027-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/NFE/000001?data=2027-01-01` | 200 | 215 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r15__NFE-200001-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/NFE/200001?data=2026-12-18` | 200 | 216 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r15__NFE-999999-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/NFE/999999?data=2026-12-18` | 404 | 377 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r15__NFSE-000001-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/NFSE/000001?data=2026-12-18` | 200 | 216 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r15__XXX-000001-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/XXX/000001?data=2026-12-18` | 422 | 283 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r15__data-formato-br | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/NFE/000001?data=01%2F01%2F2027` | 400 | 298 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r15__data-invalida | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/NFE/000001?data=2026-99-99` | 400 | 298 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r15__data-vazia | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/NFE/000001?data=` | 400 | 200 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r15__nf-e-000001-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/nf-e/000001?data=2026-12-18` | 200 | 216 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r15__sem-data | `/api/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/NFE/000001` | 400 | 200 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r16__cclass-200001 | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs-aplicavel?cClassTrib=200001&nbs=101011100&dataOcorrenciaFatoGerador=2026-12-18` | 200 | 96 | public, max-age=3600 | - | sim |
| r16__cclass-999999 | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs-aplicavel?cClassTrib=999999&nbs=101011100&dataOcorrenciaFatoGerador=2026-12-18` | 404 | 378 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r16__data-invalida | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs-aplicavel?cClassTrib=000001&nbs=101011100&dataOcorrenciaFatoGerador=2026-99-99` | 400 | 314 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r16__nbs-inexistente | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs-aplicavel?cClassTrib=000001&nbs=999999999&dataOcorrenciaFatoGerador=2026-12-18` | 200 | 96 | public, max-age=3600 | - | sim |
| r16__nbs-nao-numerico | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs-aplicavel?cClassTrib=000001&nbs=abc&dataOcorrenciaFatoGerador=2026-12-18` | 500 | 301 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r16__nbs-tamanho-errado | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs-aplicavel?cClassTrib=000001&nbs=123&dataOcorrenciaFatoGerador=2026-12-18` | 500 | 303 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r16__sem-cclass | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs-aplicavel?nbs=101011100&dataOcorrenciaFatoGerador=2026-12-18` | 400 | 201 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r16__sem-data | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs-aplicavel?cClassTrib=000001&nbs=101011100` | 400 | 216 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r16__sem-nbs | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs-aplicavel?cClassTrib=000001&dataOcorrenciaFatoGerador=2026-12-18` | 400 | 194 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r16__usa-data-em-vez-de-fato-gerador | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs-aplicavel?cClassTrib=000001&nbs=101011100&data=2026-12-18` | 400 | 216 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r16__valido-2025-12-31 | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs-aplicavel?cClassTrib=000001&nbs=101011100&dataOcorrenciaFatoGerador=2025-12-31` | 404 | 378 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r16__valido-2026-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs-aplicavel?cClassTrib=000001&nbs=101011100&dataOcorrenciaFatoGerador=2026-01-01` | 200 | 96 | public, max-age=3600 | - | sim |
| r16__valido-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs-aplicavel?cClassTrib=000001&nbs=101011100&dataOcorrenciaFatoGerador=2026-12-18` | 200 | 96 | public, max-age=3600 | - | sim |
| r16__valido-2027-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/nbs-aplicavel?cClassTrib=000001&nbs=101011100&dataOcorrenciaFatoGerador=2027-01-01` | 200 | 96 | public, max-age=3600 | - | sim |
| r17__cclass-200001 | `/api/calculadora/dados-abertos/classificacoes-tributarias/ncm-aplicavel?cClassTrib=200001&ncm=01012100&dataOcorrenciaFatoGerador=2026-12-18` | 200 | 95 | public, max-age=3600 | - | sim |
| r17__cclass-999999 | `/api/calculadora/dados-abertos/classificacoes-tributarias/ncm-aplicavel?cClassTrib=999999&ncm=01012100&dataOcorrenciaFatoGerador=2026-12-18` | 404 | 378 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r17__data-invalida | `/api/calculadora/dados-abertos/classificacoes-tributarias/ncm-aplicavel?cClassTrib=000001&ncm=01012100&dataOcorrenciaFatoGerador=2026-99-99` | 400 | 314 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r17__ncm-inexistente | `/api/calculadora/dados-abertos/classificacoes-tributarias/ncm-aplicavel?cClassTrib=000001&ncm=99999999&dataOcorrenciaFatoGerador=2026-12-18` | 200 | 95 | public, max-age=3600 | - | sim |
| r17__ncm-nao-numerico | `/api/calculadora/dados-abertos/classificacoes-tributarias/ncm-aplicavel?cClassTrib=000001&ncm=abc&dataOcorrenciaFatoGerador=2026-12-18` | 500 | 301 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r17__ncm-tamanho-errado | `/api/calculadora/dados-abertos/classificacoes-tributarias/ncm-aplicavel?cClassTrib=000001&ncm=123&dataOcorrenciaFatoGerador=2026-12-18` | 500 | 303 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r17__sem-cclass | `/api/calculadora/dados-abertos/classificacoes-tributarias/ncm-aplicavel?ncm=01012100&dataOcorrenciaFatoGerador=2026-12-18` | 400 | 201 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r17__sem-data | `/api/calculadora/dados-abertos/classificacoes-tributarias/ncm-aplicavel?cClassTrib=000001&ncm=01012100` | 400 | 216 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r17__sem-ncm | `/api/calculadora/dados-abertos/classificacoes-tributarias/ncm-aplicavel?cClassTrib=000001&dataOcorrenciaFatoGerador=2026-12-18` | 400 | 194 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r17__usa-data-em-vez-de-fato-gerador | `/api/calculadora/dados-abertos/classificacoes-tributarias/ncm-aplicavel?cClassTrib=000001&ncm=01012100&data=2026-12-18` | 400 | 216 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r17__valido-2025-12-31 | `/api/calculadora/dados-abertos/classificacoes-tributarias/ncm-aplicavel?cClassTrib=000001&ncm=01012100&dataOcorrenciaFatoGerador=2025-12-31` | 404 | 378 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r17__valido-2026-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/ncm-aplicavel?cClassTrib=000001&ncm=01012100&dataOcorrenciaFatoGerador=2026-01-01` | 200 | 95 | public, max-age=3600 | - | sim |
| r17__valido-2026-12-18 | `/api/calculadora/dados-abertos/classificacoes-tributarias/ncm-aplicavel?cClassTrib=000001&ncm=01012100&dataOcorrenciaFatoGerador=2026-12-18` | 200 | 95 | public, max-age=3600 | - | sim |
| r17__valido-2027-01-01 | `/api/calculadora/dados-abertos/classificacoes-tributarias/ncm-aplicavel?cClassTrib=000001&ncm=01012100&dataOcorrenciaFatoGerador=2027-01-01` | 200 | 95 | public, max-age=3600 | - | sim |
| r18__data-formato-br | `/api/calculadora/dados-abertos/ncm?ncm=01012100&data=01%2F01%2F2027` | 400 | 256 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r18__data-invalida | `/api/calculadora/dados-abertos/ncm?ncm=01012100&data=2026-99-99` | 400 | 256 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r18__data-vazia | `/api/calculadora/dados-abertos/ncm?ncm=01012100&data=` | 400 | 158 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r18__ncm-01012100-2025-12-31 | `/api/calculadora/dados-abertos/ncm?ncm=01012100&data=2025-12-31` | 200 | 206 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r18__ncm-01012100-2026-01-01 | `/api/calculadora/dados-abertos/ncm?ncm=01012100&data=2026-01-01` | 200 | 206 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r18__ncm-01012100-2026-12-18 | `/api/calculadora/dados-abertos/ncm?ncm=01012100&data=2026-12-18` | 200 | 206 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r18__ncm-01012100-2027-01-01 | `/api/calculadora/dados-abertos/ncm?ncm=01012100&data=2027-01-01` | 200 | 206 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r18__ncm-123-2026-12-18 | `/api/calculadora/dados-abertos/ncm?ncm=123&data=2026-12-18` | 404 | 260 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r18__ncm-22021000-2026-12-18 | `/api/calculadora/dados-abertos/ncm?ncm=22021000&data=2026-12-18` | 200 | 542 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r18__ncm-24021000-2025-12-31 | `/api/calculadora/dados-abertos/ncm?ncm=24021000&data=2025-12-31` | 200 | 450 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r18__ncm-24021000-2026-01-01 | `/api/calculadora/dados-abertos/ncm?ncm=24021000&data=2026-01-01` | 200 | 450 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r18__ncm-24021000-2026-12-18 | `/api/calculadora/dados-abertos/ncm?ncm=24021000&data=2026-12-18` | 200 | 450 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r18__ncm-24021000-2027-01-01 | `/api/calculadora/dados-abertos/ncm?ncm=24021000&data=2027-01-01` | 200 | 462 | no-cache, no-store, max-age=0, must-revalidate | 1 | sim |
| r18__ncm-99999999-2026-12-18 | `/api/calculadora/dados-abertos/ncm?ncm=99999999&data=2026-12-18` | 404 | 265 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r18__ncm-abc-2026-12-18 | `/api/calculadora/dados-abertos/ncm?ncm=abc&data=2026-12-18` | 500 | 264 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r18__ncm-vazio-2026-12-18 | `/api/calculadora/dados-abertos/ncm?ncm=&data=2026-12-18` | 500 | 264 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r18__sem-data | `/api/calculadora/dados-abertos/ncm?ncm=01012100` | 400 | 158 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r18__sem-ncm | `/api/calculadora/dados-abertos/ncm?data=2026-12-18` | 400 | 157 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r19__data-2025-12-31 | `/api/calculadora/dados-abertos/ncm/vigentes?data=2025-12-31` | 200 | 729369 | max-age=3600, public | - | sim |
| r19__data-2026-01-01 | `/api/calculadora/dados-abertos/ncm/vigentes?data=2026-01-01` | 200 | 729369 | max-age=3600, public | - | sim |
| r19__data-2026-12-18 | `/api/calculadora/dados-abertos/ncm/vigentes?data=2026-12-18` | 200 | 730495 | max-age=3600, public | - | sim |
| r19__data-2027-01-01 | `/api/calculadora/dados-abertos/ncm/vigentes?data=2027-01-01` | 200 | 730495 | max-age=3600, public | - | sim |
| r19__data-formato-br | `/api/calculadora/dados-abertos/ncm/vigentes?data=01%2F01%2F2027` | 400 | 265 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r19__data-invalida | `/api/calculadora/dados-abertos/ncm/vigentes?data=2026-99-99` | 400 | 265 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r19__data-vazia | `/api/calculadora/dados-abertos/ncm/vigentes?data=` | 400 | 167 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r19__sem-data | `/api/calculadora/dados-abertos/ncm/vigentes` | 400 | 167 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r20__data-formato-br | `/api/calculadora/dados-abertos/nbs?nbs=115021000&data=01%2F01%2F2027` | 400 | 256 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r20__data-invalida | `/api/calculadora/dados-abertos/nbs?nbs=115021000&data=2026-99-99` | 400 | 256 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r20__data-vazia | `/api/calculadora/dados-abertos/nbs?nbs=115021000&data=` | 400 | 158 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r20__nbs-101011100-2025-12-31 | `/api/calculadora/dados-abertos/nbs?nbs=101011100&data=2025-12-31` | 404 | 266 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r20__nbs-101011100-2026-01-01 | `/api/calculadora/dados-abertos/nbs?nbs=101011100&data=2026-01-01` | 200 | 280 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r20__nbs-101011100-2026-12-18 | `/api/calculadora/dados-abertos/nbs?nbs=101011100&data=2026-12-18` | 200 | 280 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r20__nbs-101011100-2027-01-01 | `/api/calculadora/dados-abertos/nbs?nbs=101011100&data=2027-01-01` | 200 | 280 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r20__nbs-115021000-2025-12-31 | `/api/calculadora/dados-abertos/nbs?nbs=115021000&data=2025-12-31` | 404 | 266 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r20__nbs-115021000-2026-01-01 | `/api/calculadora/dados-abertos/nbs?nbs=115021000&data=2026-01-01` | 200 | 310 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r20__nbs-115021000-2026-12-18 | `/api/calculadora/dados-abertos/nbs?nbs=115021000&data=2026-12-18` | 200 | 310 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r20__nbs-115021000-2027-01-01 | `/api/calculadora/dados-abertos/nbs?nbs=115021000&data=2027-01-01` | 200 | 310 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r20__nbs-12345-2026-12-18 | `/api/calculadora/dados-abertos/nbs?nbs=12345&data=2026-12-18` | 404 | 262 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r20__nbs-1234567890-2026-12-18 | `/api/calculadora/dados-abertos/nbs?nbs=1234567890&data=2026-12-18` | 404 | 267 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r20__nbs-999999999-2026-12-18 | `/api/calculadora/dados-abertos/nbs?nbs=999999999&data=2026-12-18` | 404 | 266 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r20__nbs-abc-2026-12-18 | `/api/calculadora/dados-abertos/nbs?nbs=abc&data=2026-12-18` | 500 | 264 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r20__nbs-vazio-2026-12-18 | `/api/calculadora/dados-abertos/nbs?nbs=&data=2026-12-18` | 500 | 264 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r20__sem-data | `/api/calculadora/dados-abertos/nbs?nbs=115021000` | 400 | 158 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r20__sem-nbs | `/api/calculadora/dados-abertos/nbs?data=2026-12-18` | 400 | 157 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r21__data-2025-12-31 | `/api/calculadora/dados-abertos/nbs/lista?data=2025-12-31` | 200 | 2 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r21__data-2026-01-01 | `/api/calculadora/dados-abertos/nbs/lista?data=2026-01-01` | 200 | 99639 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r21__data-2026-12-18 | `/api/calculadora/dados-abertos/nbs/lista?data=2026-12-18` | 200 | 99639 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r21__data-2027-01-01 | `/api/calculadora/dados-abertos/nbs/lista?data=2027-01-01` | 200 | 99639 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r21__data-formato-br | `/api/calculadora/dados-abertos/nbs/lista?data=01%2F01%2F2027` | 400 | 262 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r21__data-invalida | `/api/calculadora/dados-abertos/nbs/lista?data=2026-99-99` | 400 | 262 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r21__data-vazia | `/api/calculadora/dados-abertos/nbs/lista?data=` | 400 | 164 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r21__sem-data | `/api/calculadora/dados-abertos/nbs/lista` | 400 | 164 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r22__cc-000001-2025-12-31 | `/api/calculadora/dados-abertos/nbs-aplicaveis?cClassTrib=000001&data=2025-12-31` | 404 | 352 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r22__cc-000001-2026-01-01 | `/api/calculadora/dados-abertos/nbs-aplicaveis?cClassTrib=000001&data=2026-01-01` | 200 | 99639 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r22__cc-000001-2026-12-18 | `/api/calculadora/dados-abertos/nbs-aplicaveis?cClassTrib=000001&data=2026-12-18` | 200 | 99639 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r22__cc-000001-2027-01-01 | `/api/calculadora/dados-abertos/nbs-aplicaveis?cClassTrib=000001&data=2027-01-01` | 200 | 99639 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r22__cc-010001-2026-12-18 | `/api/calculadora/dados-abertos/nbs-aplicaveis?cClassTrib=010001&data=2026-12-18` | 200 | 99639 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r22__cc-200001-2026-12-18 | `/api/calculadora/dados-abertos/nbs-aplicaveis?cClassTrib=200001&data=2026-12-18` | 200 | 99639 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r22__cc-abc | `/api/calculadora/dados-abertos/nbs-aplicaveis?cClassTrib=abc&data=2026-12-18` | 400 | 146 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r22__cc-curto | `/api/calculadora/dados-abertos/nbs-aplicaveis?cClassTrib=12345&data=2026-12-18` | 400 | 146 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r22__cc-inexistente | `/api/calculadora/dados-abertos/nbs-aplicaveis?cClassTrib=999999&data=2026-12-18` | 404 | 352 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r22__cc-longo | `/api/calculadora/dados-abertos/nbs-aplicaveis?cClassTrib=0000011&data=2026-12-18` | 400 | 146 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r22__cc-vazio | `/api/calculadora/dados-abertos/nbs-aplicaveis?cClassTrib=&data=2026-12-18` | 400 | 146 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r22__data-formato-br | `/api/calculadora/dados-abertos/nbs-aplicaveis?cClassTrib=000001&data=01%2F01%2F2027` | 400 | 267 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r22__data-invalida | `/api/calculadora/dados-abertos/nbs-aplicaveis?cClassTrib=000001&data=2026-99-99` | 400 | 267 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r22__data-vazia | `/api/calculadora/dados-abertos/nbs-aplicaveis?cClassTrib=000001&data=` | 400 | 169 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r22__sem-cclass | `/api/calculadora/dados-abertos/nbs-aplicaveis?data=2026-12-18` | 400 | 175 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r22__sem-data | `/api/calculadora/dados-abertos/nbs-aplicaveis?cClassTrib=000001` | 400 | 169 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r23__data-2025-12-31 | `/api/calculadora/dados-abertos/fundamentacoes-legais?data=2025-12-31` | 200 | 2 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r23__data-2026-01-01 | `/api/calculadora/dados-abertos/fundamentacoes-legais?data=2026-01-01` | 200 | 171788 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r23__data-2026-12-18 | `/api/calculadora/dados-abertos/fundamentacoes-legais?data=2026-12-18` | 200 | 167780 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r23__data-2027-01-01 | `/api/calculadora/dados-abertos/fundamentacoes-legais?data=2027-01-01` | 200 | 167780 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r23__data-formato-br | `/api/calculadora/dados-abertos/fundamentacoes-legais?data=01%2F01%2F2027` | 400 | 274 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r23__data-invalida | `/api/calculadora/dados-abertos/fundamentacoes-legais?data=2026-99-99` | 400 | 274 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r23__data-vazia | `/api/calculadora/dados-abertos/fundamentacoes-legais?data=` | 400 | 176 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r23__sem-data | `/api/calculadora/dados-abertos/fundamentacoes-legais` | 400 | 176 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r24__data-2025-12-31 | `/api/calculadora/dados-abertos/aliquota-uniao?data=2025-12-31` | 404 | 343 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r24__data-2026-01-01 | `/api/calculadora/dados-abertos/aliquota-uniao?data=2026-01-01` | 200 | 26 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r24__data-2026-12-18 | `/api/calculadora/dados-abertos/aliquota-uniao?data=2026-12-18` | 200 | 26 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r24__data-2027-01-01 | `/api/calculadora/dados-abertos/aliquota-uniao?data=2027-01-01` | 404 | 343 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r24__data-formato-br | `/api/calculadora/dados-abertos/aliquota-uniao?data=01%2F01%2F2027` | 400 | 267 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r24__data-invalida | `/api/calculadora/dados-abertos/aliquota-uniao?data=2026-99-99` | 400 | 267 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r24__data-vazia | `/api/calculadora/dados-abertos/aliquota-uniao?data=` | 400 | 169 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r24__sem-data | `/api/calculadora/dados-abertos/aliquota-uniao` | 400 | 169 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r25__data-formato-br | `/api/calculadora/dados-abertos/aliquota-uf?codigoUf=43&data=01%2F01%2F2027` | 400 | 264 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r25__data-invalida | `/api/calculadora/dados-abertos/aliquota-uf?codigoUf=43&data=2026-99-99` | 400 | 264 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r25__data-vazia | `/api/calculadora/dados-abertos/aliquota-uf?codigoUf=43&data=` | 400 | 166 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r25__nao-numerico | `/api/calculadora/dados-abertos/aliquota-uf?codigoUf=x&data=2026-12-18` | 400 | 259 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r25__sem-codigo | `/api/calculadora/dados-abertos/aliquota-uf?data=2026-12-18` | 400 | 170 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r25__sem-data | `/api/calculadora/dados-abertos/aliquota-uf?codigoUf=43` | 400 | 166 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r25__uf-inexistente | `/api/calculadora/dados-abertos/aliquota-uf?codigoUf=99&data=2026-12-18` | 200 | 26 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r25__uf35 | `/api/calculadora/dados-abertos/aliquota-uf?codigoUf=35&data=2026-12-18` | 200 | 26 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r25__uf43-2025-12-31 | `/api/calculadora/dados-abertos/aliquota-uf?codigoUf=43&data=2025-12-31` | 404 | 338 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r25__uf43-2026-01-01 | `/api/calculadora/dados-abertos/aliquota-uf?codigoUf=43&data=2026-01-01` | 200 | 26 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r25__uf43-2026-12-18 | `/api/calculadora/dados-abertos/aliquota-uf?codigoUf=43&data=2026-12-18` | 200 | 26 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r25__uf43-2027-01-01 | `/api/calculadora/dados-abertos/aliquota-uf?codigoUf=43&data=2027-01-01` | 404 | 338 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r25__vazio | `/api/calculadora/dados-abertos/aliquota-uf?codigoUf=&data=2026-12-18` | 400 | 170 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r26__data-formato-br | `/api/calculadora/dados-abertos/aliquota-municipio?codigoMunicipio=4314902&data=01%2F01%2F2027` | 400 | 271 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r26__data-invalida | `/api/calculadora/dados-abertos/aliquota-municipio?codigoMunicipio=4314902&data=2026-99-99` | 400 | 271 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r26__data-vazia | `/api/calculadora/dados-abertos/aliquota-municipio?codigoMunicipio=4314902&data=` | 400 | 173 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r26__mun-inexistente | `/api/calculadora/dados-abertos/aliquota-municipio?codigoMunicipio=9999999&data=2026-12-18` | 200 | 26 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r26__mun3550308 | `/api/calculadora/dados-abertos/aliquota-municipio?codigoMunicipio=3550308&data=2026-12-18` | 200 | 26 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r26__mun4314902-2025-12-31 | `/api/calculadora/dados-abertos/aliquota-municipio?codigoMunicipio=4314902&data=2025-12-31` | 404 | 350 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r26__mun4314902-2026-01-01 | `/api/calculadora/dados-abertos/aliquota-municipio?codigoMunicipio=4314902&data=2026-01-01` | 200 | 26 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r26__mun4314902-2026-12-18 | `/api/calculadora/dados-abertos/aliquota-municipio?codigoMunicipio=4314902&data=2026-12-18` | 200 | 26 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r26__mun4314902-2027-01-01 | `/api/calculadora/dados-abertos/aliquota-municipio?codigoMunicipio=4314902&data=2027-01-01` | 404 | 350 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r26__nao-numerico | `/api/calculadora/dados-abertos/aliquota-municipio?codigoMunicipio=x&data=2026-12-18` | 400 | 273 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r26__sem-codigo | `/api/calculadora/dados-abertos/aliquota-municipio?data=2026-12-18` | 400 | 184 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r26__sem-data | `/api/calculadora/dados-abertos/aliquota-municipio?codigoMunicipio=4314902` | 400 | 173 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r26__vazio | `/api/calculadora/dados-abertos/aliquota-municipio?codigoMunicipio=&data=2026-12-18` | 400 | 184 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r27__data-2025-12-31 | `/api/calculadora/dados-abertos/dfe/grupos?data=2025-12-31` | 200 | 2 | max-age=3600, public | - | sim |
| r27__data-2026-01-01 | `/api/calculadora/dados-abertos/dfe/grupos?data=2026-01-01` | 200 | 2083 | max-age=3600, public | - | sim |
| r27__data-2026-12-18 | `/api/calculadora/dados-abertos/dfe/grupos?data=2026-12-18` | 200 | 2083 | max-age=3600, public | - | sim |
| r27__data-2027-01-01 | `/api/calculadora/dados-abertos/dfe/grupos?data=2027-01-01` | 200 | 2083 | max-age=3600, public | - | sim |
| r27__data-invalida | `/api/calculadora/dados-abertos/dfe/grupos?data=2026-99-99` | 400 | 263 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r27__data-vazia | `/api/calculadora/dados-abertos/dfe/grupos?data=` | 200 | 2083 | max-age=3600, public | - | não |
| r27__sem-data | `/api/calculadora/dados-abertos/dfe/grupos` | 200 | 2083 | max-age=3600, public | - | não |
| r28__data-2025-12-31 | `/api/calculadora/dados-abertos/ator/grupos?data=2025-12-31` | 200 | 2 | max-age=3600, public | - | sim |
| r28__data-2026-01-01 | `/api/calculadora/dados-abertos/ator/grupos?data=2026-01-01` | 200 | 9437 | max-age=3600, public | - | sim |
| r28__data-2026-12-18 | `/api/calculadora/dados-abertos/ator/grupos?data=2026-12-18` | 200 | 9437 | max-age=3600, public | - | sim |
| r28__data-2027-01-01 | `/api/calculadora/dados-abertos/ator/grupos?data=2027-01-01` | 200 | 9437 | max-age=3600, public | - | sim |
| r28__data-invalida | `/api/calculadora/dados-abertos/ator/grupos?data=2026-99-99` | 400 | 264 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r28__papel-ADQUIRENTE | `/api/calculadora/dados-abertos/ator/grupos?data=2026-12-18&papel=ADQUIRENTE` | 200 | 3832 | max-age=3600, public | - | sim |
| r28__papel-FORNECEDOR | `/api/calculadora/dados-abertos/ator/grupos?data=2026-12-18&papel=FORNECEDOR` | 200 | 7123 | max-age=3600, public | - | sim |
| r28__papel-FORNECEDOR-2027 | `/api/calculadora/dados-abertos/ator/grupos?data=2027-01-01&papel=FORNECEDOR` | 200 | 7123 | max-age=3600, public | - | sim |
| r28__papel-INVALIDO | `/api/calculadora/dados-abertos/ator/grupos?data=2026-12-18&papel=INVALIDO` | 400 | 263 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r28__papel-minuscula-fornecedor | `/api/calculadora/dados-abertos/ator/grupos?data=2026-12-18&papel=fornecedor` | 400 | 265 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r28__papel-vazio | `/api/calculadora/dados-abertos/ator/grupos?data=2026-12-18&papel=` | 200 | 9437 | max-age=3600, public | - | sim |
| r28__sem-data | `/api/calculadora/dados-abertos/ator/grupos` | 400 | 166 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r29__NFCE-010001-2026-12-18 | `/api/calculadora/dados-abertos/nomenclatura/NFCE/010001?data=2026-12-18` | 200 | 141 | max-age=3600, public | - | sim |
| r29__NFE-000001-2025-12-31 | `/api/calculadora/dados-abertos/nomenclatura/NFE/000001?data=2025-12-31` | 404 | 361 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r29__NFE-000001-2026-01-01 | `/api/calculadora/dados-abertos/nomenclatura/NFE/000001?data=2026-01-01` | 200 | 140 | max-age=3600, public | - | sim |
| r29__NFE-000001-2026-12-18 | `/api/calculadora/dados-abertos/nomenclatura/NFE/000001?data=2026-12-18` | 200 | 140 | max-age=3600, public | - | sim |
| r29__NFE-000001-2027-01-01 | `/api/calculadora/dados-abertos/nomenclatura/NFE/000001?data=2027-01-01` | 200 | 140 | max-age=3600, public | - | sim |
| r29__NFE-200001-2026-12-18 | `/api/calculadora/dados-abertos/nomenclatura/NFE/200001?data=2026-12-18` | 200 | 140 | max-age=3600, public | - | sim |
| r29__NFE-999999-2026-12-18 | `/api/calculadora/dados-abertos/nomenclatura/NFE/999999?data=2026-12-18` | 404 | 361 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r29__NFSE-000001-2026-12-18 | `/api/calculadora/dados-abertos/nomenclatura/NFSE/000001?data=2026-12-18` | 200 | 141 | max-age=3600, public | - | sim |
| r29__XXX-000001-2026-12-18 | `/api/calculadora/dados-abertos/nomenclatura/XXX/000001?data=2026-12-18` | 422 | 261 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r29__data-formato-br | `/api/calculadora/dados-abertos/nomenclatura/NFE/000001?data=01%2F01%2F2027` | 400 | 276 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r29__data-invalida | `/api/calculadora/dados-abertos/nomenclatura/NFE/000001?data=2026-99-99` | 400 | 276 | no-cache, no-store, max-age=0, must-revalidate | - | não |
| r29__data-vazia | `/api/calculadora/dados-abertos/nomenclatura/NFE/000001?data=` | 400 | 178 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r29__nf-e-000001-2026-12-18 | `/api/calculadora/dados-abertos/nomenclatura/nf-e/000001?data=2026-12-18` | 200 | 141 | max-age=3600, public | - | sim |
| r29__sem-data | `/api/calculadora/dados-abertos/nomenclatura/NFE/000001` | 400 | 178 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r30__data-ignorada | `/api/calculadora/dados-abertos/redutores-compra-governamental?data=2027-01-01` | 200 | 45 | max-age=3600, public | - | sim |
| r30__tipico | `/api/calculadora/dados-abertos/redutores-compra-governamental` | 200 | 45 | max-age=3600, public | - | sim |
| r31__data-ignorada | `/api/calculadora/dados-abertos/transferencias-cbs?data=2027-01-01` | 200 | 406 | max-age=3600, public | - | sim |
| r31__tipico | `/api/calculadora/dados-abertos/transferencias-cbs` | 200 | 406 | max-age=3600, public | - | sim |
| r32__data-ignorada | `/api/calculadora/dados-abertos/transferencias-ibs?data=2027-01-01` | 200 | 114 | max-age=3600, public | - | sim |
| r32__tipico | `/api/calculadora/dados-abertos/transferencias-ibs` | 200 | 114 | max-age=3600, public | - | sim |
| r33__com-data-ignorada | `/api/calculadora/dados-abertos/versao?data=2027-01-01` | 200 | 172 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r33__tipico | `/api/calculadora/dados-abertos/versao` | 200 | 172 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-CAL-001 | `/api/calculadora/observabilidade/erros?codigo=CAL-001` | 200 | 168 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-CAL-002 | `/api/calculadora/observabilidade/erros?codigo=CAL-002` | 200 | 182 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-CAL-003 | `/api/calculadora/observabilidade/erros?codigo=CAL-003` | 200 | 182 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-CAL-004 | `/api/calculadora/observabilidade/erros?codigo=CAL-004` | 200 | 180 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-CAL-005 | `/api/calculadora/observabilidade/erros?codigo=CAL-005` | 200 | 170 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-CAL-006 | `/api/calculadora/observabilidade/erros?codigo=CAL-006` | 200 | 159 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-CAL-007 | `/api/calculadora/observabilidade/erros?codigo=CAL-007` | 200 | 187 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-CAL-008 | `/api/calculadora/observabilidade/erros?codigo=CAL-008` | 200 | 175 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-CAL-009 | `/api/calculadora/observabilidade/erros?codigo=CAL-009` | 200 | 186 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-CAL-010 | `/api/calculadora/observabilidade/erros?codigo=CAL-010` | 200 | 185 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-CAL-011 | `/api/calculadora/observabilidade/erros?codigo=CAL-011` | 200 | 174 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-CAL-012 | `/api/calculadora/observabilidade/erros?codigo=CAL-012` | 200 | 182 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-CAL-999 | `/api/calculadora/observabilidade/erros?codigo=CAL-999` | 200 | 173 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-001 | `/api/calculadora/observabilidade/erros?codigo=REG-001` | 200 | 198 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-002 | `/api/calculadora/observabilidade/erros?codigo=REG-002` | 200 | 171 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-003 | `/api/calculadora/observabilidade/erros?codigo=REG-003` | 200 | 171 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-004 | `/api/calculadora/observabilidade/erros?codigo=REG-004` | 200 | 193 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-005 | `/api/calculadora/observabilidade/erros?codigo=REG-005` | 200 | 194 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-006 | `/api/calculadora/observabilidade/erros?codigo=REG-006` | 200 | 214 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-007 | `/api/calculadora/observabilidade/erros?codigo=REG-007` | 200 | 172 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-008 | `/api/calculadora/observabilidade/erros?codigo=REG-008` | 200 | 185 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-009 | `/api/calculadora/observabilidade/erros?codigo=REG-009` | 200 | 202 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-010 | `/api/calculadora/observabilidade/erros?codigo=REG-010` | 200 | 184 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-011 | `/api/calculadora/observabilidade/erros?codigo=REG-011` | 200 | 156 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-012 | `/api/calculadora/observabilidade/erros?codigo=REG-012` | 200 | 156 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-013 | `/api/calculadora/observabilidade/erros?codigo=REG-013` | 200 | 207 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-014 | `/api/calculadora/observabilidade/erros?codigo=REG-014` | 200 | 214 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-015 | `/api/calculadora/observabilidade/erros?codigo=REG-015` | 200 | 169 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-016 | `/api/calculadora/observabilidade/erros?codigo=REG-016` | 200 | 169 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-018 | `/api/calculadora/observabilidade/erros?codigo=REG-018` | 200 | 146 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-019 | `/api/calculadora/observabilidade/erros?codigo=REG-019` | 200 | 144 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-020 | `/api/calculadora/observabilidade/erros?codigo=REG-020` | 200 | 135 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-021 | `/api/calculadora/observabilidade/erros?codigo=REG-021` | 200 | 158 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-022 | `/api/calculadora/observabilidade/erros?codigo=REG-022` | 200 | 201 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-023 | `/api/calculadora/observabilidade/erros?codigo=REG-023` | 200 | 150 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-024 | `/api/calculadora/observabilidade/erros?codigo=REG-024` | 200 | 140 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-025 | `/api/calculadora/observabilidade/erros?codigo=REG-025` | 200 | 179 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-026 | `/api/calculadora/observabilidade/erros?codigo=REG-026` | 200 | 207 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-027 | `/api/calculadora/observabilidade/erros?codigo=REG-027` | 200 | 206 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-028 | `/api/calculadora/observabilidade/erros?codigo=REG-028` | 200 | 209 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-029 | `/api/calculadora/observabilidade/erros?codigo=REG-029` | 200 | 232 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-030 | `/api/calculadora/observabilidade/erros?codigo=REG-030` | 200 | 235 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-031 | `/api/calculadora/observabilidade/erros?codigo=REG-031` | 200 | 190 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-032 | `/api/calculadora/observabilidade/erros?codigo=REG-032` | 200 | 238 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-033 | `/api/calculadora/observabilidade/erros?codigo=REG-033` | 200 | 257 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-034 | `/api/calculadora/observabilidade/erros?codigo=REG-034` | 200 | 175 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-035 | `/api/calculadora/observabilidade/erros?codigo=REG-035` | 200 | 223 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-036 | `/api/calculadora/observabilidade/erros?codigo=REG-036` | 200 | 231 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-REG-037 | `/api/calculadora/observabilidade/erros?codigo=REG-037` | 200 | 201 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-VAL-000 | `/api/calculadora/observabilidade/erros?codigo=VAL-000` | 200 | 153 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-VAL-001 | `/api/calculadora/observabilidade/erros?codigo=VAL-001` | 200 | 150 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-VAL-002 | `/api/calculadora/observabilidade/erros?codigo=VAL-002` | 200 | 135 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-VAL-003 | `/api/calculadora/observabilidade/erros?codigo=VAL-003` | 200 | 132 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-VAL-004 | `/api/calculadora/observabilidade/erros?codigo=VAL-004` | 200 | 166 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-VAL-005 | `/api/calculadora/observabilidade/erros?codigo=VAL-005` | 200 | 141 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-VAL-006 | `/api/calculadora/observabilidade/erros?codigo=VAL-006` | 200 | 140 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-VAL-007 | `/api/calculadora/observabilidade/erros?codigo=VAL-007` | 200 | 157 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-VAL-008 | `/api/calculadora/observabilidade/erros?codigo=VAL-008` | 200 | 156 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-VAL-009 | `/api/calculadora/observabilidade/erros?codigo=VAL-009` | 200 | 136 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-VAL-010 | `/api/calculadora/observabilidade/erros?codigo=VAL-010` | 200 | 166 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-VAL-011 | `/api/calculadora/observabilidade/erros?codigo=VAL-011` | 200 | 111 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-VAL-012 | `/api/calculadora/observabilidade/erros?codigo=VAL-012` | 200 | 134 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-VAL-013 | `/api/calculadora/observabilidade/erros?codigo=VAL-013` | 200 | 133 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-VAL-014 | `/api/calculadora/observabilidade/erros?codigo=VAL-014` | 200 | 152 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-VAL-015 | `/api/calculadora/observabilidade/erros?codigo=VAL-015` | 200 | 156 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-espaco | `/api/calculadora/observabilidade/erros?codigo=%20REG-001` | 404 | 0 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-inexistente | `/api/calculadora/observabilidade/erros?codigo=XYZ-999` | 404 | 0 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-minuscula | `/api/calculadora/observabilidade/erros?codigo=reg-001` | 404 | 0 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__codigo-vazio | `/api/calculadora/observabilidade/erros?codigo=` | 404 | 0 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
| r34__sem-codigo | `/api/calculadora/observabilidade/erros` | 400 | 164 | no-cache, no-store, max-age=0, must-revalidate | - | sim |
