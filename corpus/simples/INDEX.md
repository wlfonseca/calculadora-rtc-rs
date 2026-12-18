# Corpus de paridade: Simples Nacional

Gerado por chamada real ao serviço Java do Simples (`deploy-rtc-simples-1`, via `RTC_SIMPLES_URL` de `deploy-nfse-prod-a-1`), uma por vez, com pausa. Só cálculo e leitura, sem efeito colateral. Rotas com o context-path `/api`.
`request.json` é o corpo byte a byte dos POST (mesmo para JSON inválido) ou, nos GET, `{metodo, rota, query, url}`; `rota.txt` é a rota sem query; `response.json` é o corpo exato da resposta (pode estar vazio); `meta.json` traz método, status, tamanho, sha256, cabeçalhos relevantes (content-type, x-calc-*, cache-control, allow), grupo e o **ramo ou regra** mirado.
Casos com `repete_de` repetem a mesma chamada de outro caso, para detectar não determinismo; `meta.json` registra `nao_deterministico` e `variacao_entre_repeticoes`. O `timestamp` dos ProblemDetail sempre varia (`variavel: ["timestamp"]`).
`itens` = tamanho de `objetos` (ou da lista, nos GET de lista); `erros` = soma dos `erros` por item mais `errors` do corpo, ou 1 para ProblemDetail sem lista.

Total: **498** casos.

## Distribuição

### Por rota

| rota | casos |
|---|---|
| `DELETE /api/calculadora/observabilidade/simples-nacional` | 1 |
| `DELETE /api/calculadora/simples-nacional/atividades` | 1 |
| `DELETE /api/versao` | 1 |
| `GET /` | 1 |
| `GET /api/` | 1 |
| `GET /api/actuator/health` | 1 |
| `GET /api/calculadora/../versao` | 1 |
| `GET /api/calculadora/dados-abertos/ncm/vigentes` | 1 |
| `GET /api/calculadora/observabilidade/erros` | 1 |
| `GET /api/calculadora/observabilidade/simples-nacional` | 1 |
| `GET /api/calculadora/observabilidade/simples-nacional/erros` | 35 |
| `GET /api/calculadora/simples-nacional` | 1 |
| `GET /api/calculadora/simples-nacional/atividades` | 31 |
| `GET /api/calculadora/simples-nacional/atividades/{codigo}` | 23 |
| `GET /api/calculadora/xyz` | 1 |
| `GET /api/versao` | 3 |
| `GET /api/versao/` | 1 |
| `GET /api/versao/status` | 2 |
| `GET /versao` | 1 |
| `HEAD /api/versao` | 1 |
| `OPTIONS /api/calculadora/observabilidade/simples-nacional/nao-assistido` | 1 |
| `OPTIONS /api/versao` | 1 |
| `POST /api/calculadora/observabilidade/simples-nacional` | 196 |
| `POST /api/calculadora/observabilidade/simples-nacional/erros` | 1 |
| `POST /api/calculadora/observabilidade/simples-nacional/nao-assistido` | 186 |
| `POST /api/calculadora/observabilidade/simples-nacional/xyz` | 1 |
| `POST /api/versao` | 1 |
| `PUT /api/calculadora/observabilidade/simples-nacional/nao-assistido` | 1 |
| `PUT /api/versao` | 1 |

### Por status HTTP

| status | casos |
|---|---|
| 200 | 353 |
| 302 | 1 |
| 400 | 25 |
| 404 | 25 |
| 405 | 8 |
| 415 | 5 |
| 422 | 80 |
| 500 | 1 |

### Rota x status

| rota | status | casos |
|---|---|---|
| `DELETE /api/calculadora/observabilidade/simples-nacional` | 405 | 1 |
| `DELETE /api/calculadora/simples-nacional/atividades` | 405 | 1 |
| `DELETE /api/versao` | 405 | 1 |
| `GET /` | 404 | 1 |
| `GET /api/` | 302 | 1 |
| `GET /api/actuator/health` | 404 | 1 |
| `GET /api/calculadora/../versao` | 400 | 1 |
| `GET /api/calculadora/dados-abertos/ncm/vigentes` | 404 | 1 |
| `GET /api/calculadora/observabilidade/erros` | 404 | 1 |
| `GET /api/calculadora/observabilidade/simples-nacional` | 405 | 1 |
| `GET /api/calculadora/observabilidade/simples-nacional/erros` | 200 | 25 |
| `GET /api/calculadora/observabilidade/simples-nacional/erros` | 404 | 10 |
| `GET /api/calculadora/simples-nacional` | 404 | 1 |
| `GET /api/calculadora/simples-nacional/atividades` | 200 | 21 |
| `GET /api/calculadora/simples-nacional/atividades` | 400 | 10 |
| `GET /api/calculadora/simples-nacional/atividades/{codigo}` | 200 | 15 |
| `GET /api/calculadora/simples-nacional/atividades/{codigo}` | 400 | 2 |
| `GET /api/calculadora/simples-nacional/atividades/{codigo}` | 404 | 6 |
| `GET /api/calculadora/xyz` | 404 | 1 |
| `GET /api/versao` | 200 | 3 |
| `GET /api/versao/` | 404 | 1 |
| `GET /api/versao/status` | 200 | 2 |
| `GET /versao` | 404 | 1 |
| `HEAD /api/versao` | 200 | 1 |
| `OPTIONS /api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 |
| `OPTIONS /api/versao` | 200 | 1 |
| `POST /api/calculadora/observabilidade/simples-nacional` | 200 | 152 |
| `POST /api/calculadora/observabilidade/simples-nacional` | 400 | 7 |
| `POST /api/calculadora/observabilidade/simples-nacional` | 415 | 3 |
| `POST /api/calculadora/observabilidade/simples-nacional` | 422 | 33 |
| `POST /api/calculadora/observabilidade/simples-nacional` | 500 | 1 |
| `POST /api/calculadora/observabilidade/simples-nacional/erros` | 405 | 1 |
| `POST /api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 132 |
| `POST /api/calculadora/observabilidade/simples-nacional/nao-assistido` | 400 | 5 |
| `POST /api/calculadora/observabilidade/simples-nacional/nao-assistido` | 415 | 2 |
| `POST /api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 | 47 |
| `POST /api/calculadora/observabilidade/simples-nacional/xyz` | 404 | 1 |
| `POST /api/versao` | 405 | 1 |
| `PUT /api/calculadora/observabilidade/simples-nacional/nao-assistido` | 405 | 1 |
| `PUT /api/versao` | 405 | 1 |

### Por grupo

| grupo | casos |
|---|---|
| classico-aliquota | 14 |
| classico-arredondamento | 10 |
| classico-atividade | 17 |
| classico-base | 18 |
| classico-cclasstrib | 14 |
| classico-compragov | 18 |
| classico-data | 10 |
| classico-escopo | 15 |
| classico-itens | 14 |
| classico-nomenclatura | 18 |
| classico-tpdoc | 18 |
| classico-tprbsn | 19 |
| get-atividade-codigo | 23 |
| get-atividades | 31 |
| get-erros | 35 |
| get-sondagem | 8 |
| get-versao | 14 |
| http-estrutura | 26 |
| na-aliquotas | 19 |
| na-atividade-crt | 8 |
| na-compragov | 6 |
| na-crt | 13 |
| na-escolha-par | 39 |
| na-iss-crt | 4 |
| na-itens-crt | 8 |
| na-nfse-item | 29 |
| na-nfse-regime | 25 |
| na-tpdoc | 8 |
| na-tprbsn | 12 |
| na-vocabulario | 5 |

### Não determinismo entre repetições

Nenhuma variação além do `timestamp` (e do cabeçalho `date`, que não é gravado).

## Casos

| nome | chamada | status | itens | erros | grupo | ramo ou regra |
|---|---|---|---|---|---|---|
| s001__classico-base__base-0--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-base | baseCalculo: formato 13v2, ausência, tipo JSON, trim |
| s003__classico-base__base-1-centavo--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-base | baseCalculo: formato 13v2, ausência, tipo JSON, trim |
| s005__classico-base__base-333-33--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-base | baseCalculo: formato 13v2, ausência, tipo JSON, trim |
| s005__classico-base__base-333-33--classico__rep2 | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-base | baseCalculo: formato 13v2, ausência, tipo JSON, trim [repetição] |
| s007__classico-base__base-inteiro-sem-casas--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-base | baseCalculo: formato 13v2, ausência, tipo JSON, trim |
| s009__classico-base__base-max-13-inteiros--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-base | baseCalculo: formato 13v2, ausência, tipo JSON, trim |
| s012__classico-base__base-ponto-final--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-base | baseCalculo: formato 13v2, ausência, tipo JSON, trim |
| s014__classico-base__base-sinal-mais--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-base | baseCalculo: formato 13v2, ausência, tipo JSON, trim |
| s017__classico-base__base-espacos--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-base | baseCalculo: formato 13v2, ausência, tipo JSON, trim |
| s019__classico-base__base-negativo--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-base | baseCalculo: formato 13v2, ausência, tipo JSON, trim |
| s019__classico-base__base-negativo--classico__rep2 | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-base | baseCalculo: formato 13v2, ausência, tipo JSON, trim [repetição] |
| s020__classico-base__base-negativo-abc--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-base | baseCalculo: formato 13v2, ausência, tipo JSON, trim |
| s021__classico-base__base-letras--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-base | baseCalculo: formato 13v2, ausência, tipo JSON, trim |
| s021__classico-base__base-letras--classico__rep2 | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-base | baseCalculo: formato 13v2, ausência, tipo JSON, trim [repetição] |
| s024__classico-base__base-nulo--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-base | baseCalculo: formato 13v2, ausência, tipo JSON, trim |
| s026__classico-base__base-numero-json-frac--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-base | baseCalculo: formato 13v2, ausência, tipo JSON, trim |
| s029__classico-base__base-objeto--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 400 |  | 1 | classico-base | baseCalculo: formato 13v2, ausência, tipo JSON, trim |
| s031__classico-base__base-acima-sublimite-3600000--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-base | baseCalculo: formato 13v2, ausência, tipo JSON, trim |
| s034__classico-arredondamento__base-0.50-aliq-1.00--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-arredondamento | HALF_EVEN no valor por tributo (2 casas) |
| s035__classico-arredondamento__base-0.50-aliq-1.50--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-arredondamento | HALF_EVEN no valor por tributo (2 casas) |
| s037__classico-arredondamento__base-3.50-aliq-1.00--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-arredondamento | HALF_EVEN no valor por tributo (2 casas) |
| s039__classico-arredondamento__base-0.01-aliq-50--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-arredondamento | HALF_EVEN no valor por tributo (2 casas) |
| s041__classico-arredondamento__base-160.40-aliq-1.25--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-arredondamento | HALF_EVEN no valor por tributo (2 casas) |
| s043__classico-arredondamento__base-950.00-aliq-1.25--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-arredondamento | HALF_EVEN no valor por tributo (2 casas) |
| s045__classico-arredondamento__vetor-987654-32--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-arredondamento | vetor dourado: todas as casas da alíquota entram na conta |
| s046__classico-arredondamento__vetor-is-950-50--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-arredondamento | vIS não compõe a receita; totalItem soma IS |
| s047__classico-arredondamento__vetor-tres-itens--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 3 | 0 | classico-arredondamento | totais somam valores já arredondados |
| s048__classico-arredondamento__aliquota-exibida-5-casas-a--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-arredondamento | alíquota de saída arredonda a 4 casas HALF_EVEN |
| s050__classico-aliquota__pcbs-zero--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-aliquota | pCBSSN: formato 3.34, negativa, ausente quando exigida (VSN-004/005) |
| s052__classico-aliquota__pcbs-100--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-aliquota | pCBSSN: formato 3.34, negativa, ausente quando exigida (VSN-004/005) |
| s054__classico-aliquota__pcbs-34-casas--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-aliquota | pCBSSN: formato 3.34, negativa, ausente quando exigida (VSN-004/005) |
| s056__classico-aliquota__pcbs-negativa--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-aliquota | pCBSSN: formato 3.34, negativa, ausente quando exigida (VSN-004/005) |
| s058__classico-aliquota__pcbs-virgula--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-aliquota | pCBSSN: formato 3.34, negativa, ausente quando exigida (VSN-004/005) |
| s060__classico-aliquota__pcbs-espacos--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-aliquota | pCBSSN: formato 3.34, negativa, ausente quando exigida (VSN-004/005) |
| s062__classico-aliquota__pcbs-nula--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-aliquota | pCBSSN: formato 3.34, negativa, ausente quando exigida (VSN-004/005) |
| s065__classico-aliquota__pcbs-3-int--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-aliquota | pCBSSN: formato 3.34, negativa, ausente quando exigida (VSN-004/005) |
| s067__classico-aliquota__pibs-negativa--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-aliquota | pIBSSN: formato 3.34, ausente quando exigida (VSN-006/007) |
| s069__classico-aliquota__pibs-nula--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-aliquota | pIBSSN: formato 3.34, ausente quando exigida (VSN-006/007) |
| s071__classico-aliquota__ambas-ausentes--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 2 | classico-aliquota | alíquotas ausentes com tpRBSN 1: VSN-004 e VSN-006 |
| s073__classico-aliquota__is-negativo--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-aliquota | valorImpostoSeletivo: formato 13v2 e valor |
| s075__classico-aliquota__is-letras--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-aliquota | valorImpostoSeletivo: formato 13v2 e valor |
| s077__classico-aliquota__is-50--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-aliquota | valorImpostoSeletivo: formato 13v2 e valor |
| s080__classico-tprbsn__tprbsn-0-crt1--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-tprbsn | tpRBSN 0: fator/pendente/regime crt1 (tabela 8.1, 8.2) |
| s081__classico-tprbsn__tprbsn-0-crt2--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-tprbsn | tpRBSN 0: fator/pendente/regime crt2 (tabela 8.1, 8.2) |
| s083__classico-tprbsn__tprbsn-0-sem-aliquotas--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-tprbsn | tpRBSN 0 sem alíquotas informadas |
| s085__classico-tprbsn__tprbsn-1-crt2--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-tprbsn | tpRBSN 1: fator/pendente/regime crt2 (tabela 8.1, 8.2) |
| s087__classico-tprbsn__tprbsn-1-sem-aliquotas--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 2 | classico-tprbsn | tpRBSN 1 sem alíquotas informadas |
| s089__classico-tprbsn__tprbsn-2-crt2--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-tprbsn | tpRBSN 2: fator/pendente/regime crt2 (tabela 8.1, 8.2) |
| s090__classico-tprbsn__tprbsn-2-crt3-reg2--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-tprbsn | tpRBSN 2: fator/pendente/regime crt3-reg2 (tabela 8.1, 8.2) |
| s092__classico-tprbsn__tprbsn-3-crt1--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-tprbsn | tpRBSN 3: fator/pendente/regime crt1 (tabela 8.1, 8.2) |
| s094__classico-tprbsn__tprbsn-3-crt3-reg2--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-tprbsn | tpRBSN 3: fator/pendente/regime crt3-reg2 (tabela 8.1, 8.2) |
| s096__classico-tprbsn__tprbsn-4-crt1--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-tprbsn | tpRBSN 4: fator/pendente/regime crt1 (tabela 8.1, 8.2) |
| s096__classico-tprbsn__tprbsn-4-crt1--classico__rep2 | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-tprbsn | tpRBSN 4: fator/pendente/regime crt1 (tabela 8.1, 8.2) [repetição] |
| s097__classico-tprbsn__tprbsn-4-crt2--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-tprbsn | tpRBSN 4: fator/pendente/regime crt2 (tabela 8.1, 8.2) |
| s099__classico-tprbsn__tprbsn-4-sem-aliquotas--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 2 | classico-tprbsn | tpRBSN 4 sem alíquotas informadas |
| s1001__get-atividade-codigo__05-tpdoc-57--atividade-codigo | GET `/api/calculadora/simples-nacional/atividades/05` `?data=2027-03-15&tpDoc=57` | 200 |  | 0 | get-atividade-codigo | atividade 05 em tpDoc 57: true |
| s1003__get-atividade-codigo__01-tpdoc-999--atividade-codigo | GET `/api/calculadora/simples-nacional/atividades/01` `?data=2027-03-15&tpDoc=999` | 400 |  | 1 | get-atividade-codigo | tpDoc desconhecido: 400 |
| s1005__get-atividade-codigo__09-2027-01-01--atividade-codigo | GET `/api/calculadora/simples-nacional/atividades/09` `?data=2027-01-01` | 200 |  | 0 | get-atividade-codigo | atividade em várias datas |
| s1008__get-versao__versao--api-versao | GET `/api/versao` | 200 |  | 0 | get-versao | versão do app e da base (GET /api/versao) |
| s1008__get-versao__versao--api-versao__rep2 | GET `/api/versao` | 200 |  | 0 | get-versao | versão do app e da base (GET /api/versao) [repetição] |
| s1009__get-versao__versao-status--api-versao-status | GET `/api/versao/status` | 200 |  | 0 | get-versao | versão/status do perfil offline |
| s1009__get-versao__versao-status--api-versao-status__rep2 | GET `/api/versao/status` | 200 |  | 0 | get-versao | versão/status do perfil offline [repetição] |
| s100__classico-tprbsn__tprbsn-9-crt1--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-tprbsn | tpRBSN 9: fator/pendente/regime crt1 (tabela 8.1, 8.2) |
| s1010__get-versao__versao-sem-api--versao | GET `/versao` | 404 |  | 0 | get-versao | sem /api: 404 [corpo não JSON] |
| s1011__get-versao__versao-barra-final--api-versao | GET `/api/versao/` | 404 |  | 1 | get-versao | barra final |
| s1012__get-versao__versao-query--api-versao | GET `/api/versao` `?x=1` | 200 |  | 0 | get-versao | query ignorada |
| s1013__get-versao__versao-post--api-versao | POST `/api/versao` | 405 |  | 1 | get-versao | POST em /versao: 405 |
| s1014__get-versao__versao-put--api-versao | PUT `/api/versao` | 405 |  | 1 | get-versao | PUT em /versao: 405 |
| s1015__get-versao__versao-delete--api-versao | DELETE `/api/versao` | 405 |  | 1 | get-versao | DELETE em /versao: 405 |
| s1016__get-versao__versao-options--api-versao | OPTIONS `/api/versao` | 200 |  | 0 | get-versao | OPTIONS em /versao [corpo vazio] |
| s1017__get-versao__versao-head--api-versao | HEAD `/api/versao` | 200 |  | 0 | get-versao | HEAD em /versao [corpo vazio] |
| s1018__get-versao__erros-post--erros | POST `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-001` | 405 |  | 1 | get-versao | POST em /erros: 405 |
| s1021__get-versao__atividades-delete--atividades | DELETE `/api/calculadora/simples-nacional/atividades` `?data=2027-03-15` | 405 |  | 1 | get-versao | DELETE em /atividades: 405 |
| s1024__get-sondagem__raiz-- | GET `/` | 404 |  | 0 | get-sondagem | rota inexistente ou fora do escopo do Simples (dados abertos não existem neste serviço) [corpo não JSON] |
| s1026__get-sondagem__api-barra--api | GET `/api/` | 302 |  | 0 | get-sondagem | rota inexistente ou fora do escopo do Simples (dados abertos não existem neste serviço) [corpo vazio] |
| s1029__get-sondagem__actuator-health--api-actuator-health | GET `/api/actuator/health` | 404 |  | 1 | get-sondagem | rota inexistente ou fora do escopo do Simples (dados abertos não existem neste serviço) |
| s102__classico-tprbsn__tprbsn-9-crt3-reg2--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-tprbsn | tpRBSN 9: fator/pendente/regime crt3-reg2 (tabela 8.1, 8.2) |
| s1031__get-sondagem__simples-nacional-raiz--api-calculadora-simples-nacion | GET `/api/calculadora/simples-nacional` | 404 |  | 1 | get-sondagem | rota inexistente ou fora do escopo do Simples (dados abertos não existem neste serviço) |
| s1034__get-sondagem__dados-abertos-ncm--api-calculadora-dados-abertos- | GET `/api/calculadora/dados-abertos/ncm/vigentes` | 404 |  | 1 | get-sondagem | rota inexistente ou fora do escopo do Simples (dados abertos não existem neste serviço) |
| s1036__get-sondagem__observabilidade-erros-regular--api-calculadora-observabilidad | GET `/api/calculadora/observabilidade/erros` | 404 |  | 1 | get-sondagem | rota inexistente ou fora do escopo do Simples (dados abertos não existem neste serviço) |
| s1039__get-sondagem__xyz--api-calculadora-xyz | GET `/api/calculadora/xyz` | 404 |  | 1 | get-sondagem | rota inexistente ou fora do escopo do Simples (dados abertos não existem neste serviço) |
| s1040__get-sondagem__traversal--api-calculadora-versao | GET `/api/calculadora/../versao` | 400 |  | 0 | get-sondagem | rota inexistente ou fora do escopo do Simples (dados abertos não existem neste serviço) |
| s104__classico-tprbsn__tprbsn-4-sem-ncm--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-tprbsn | cClassTrib 550001 exige NCM: sem NCM |
| s106__classico-tprbsn__tprbsn-1-atividade-90--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-tprbsn | VSN-023: atividade 90 com tpRBSN 1 |
| s107__classico-tprbsn__tprbsn-9-atividade-90--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-tprbsn | atividade 90 com tpRBSN 9 (não vedado) |
| s109__classico-tprbsn__tprbsn-2-atividade-90--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-tprbsn | VSN-023: atividade 90 com tpRBSN 2 |
| s111__classico-cclasstrib__cclass-vazio--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-cclasstrib | cClassTrib: VSN-020/021/022 e trim |
| s113__classico-cclasstrib__cclass-desconhecido--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-cclasstrib | cClassTrib: VSN-020/021/022 e trim |
| s116__classico-cclasstrib__cclass-letras--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-cclasstrib | cClassTrib: VSN-020/021/022 e trim |
| s119__classico-cclasstrib__cclass-tpdoc-incompativel-200019--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-cclasstrib | cClassTrib: VSN-020/021/022 e trim |
| s121__classico-cclasstrib__cclass-so-91-200021--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-cclasstrib | cClassTrib: VSN-020/021/022 e trim |
| s124__classico-cclasstrib__nao-implementado-620001--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-cclasstrib | VSN-027 NAO_IMPLEMENTADO (TRTR_IN_POSSUI_AJUSTE) |
| s125__classico-cclasstrib__nao-implementado-620002--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-cclasstrib | VSN-027 NAO_IMPLEMENTADO (TRTR_IN_POSSUI_AJUSTE) |
| s126__classico-cclasstrib__nao-implementado-620006--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-cclasstrib | VSN-027 NAO_IMPLEMENTADO (TRTR_IN_POSSUI_AJUSTE) |
| s127__classico-cclasstrib__nao-implementado-620007--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-cclasstrib | VSN-027 NAO_IMPLEMENTADO (TRTR_IN_POSSUI_AJUSTE) |
| s128__classico-cclasstrib__nao-implementado-800001--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-cclasstrib | VSN-027 NAO_IMPLEMENTADO (TRTR_IN_POSSUI_AJUSTE) |
| s131__classico-cclasstrib__nao-implementado-811001--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-cclasstrib | VSN-027 NAO_IMPLEMENTADO (TRTR_IN_POSSUI_AJUSTE) |
| s133__classico-cclasstrib__nao-implementado-830001--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-cclasstrib | VSN-027 NAO_IMPLEMENTADO (TRTR_IN_POSSUI_AJUSTE) |
| s136__classico-cclasstrib__nao-implementado-220001--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-cclasstrib | VSN-027 NAO_IMPLEMENTADO (TRTR_IN_POSSUI_AJUSTE) |
| s139__classico-cclasstrib__nao-implementado-e-valido--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 3 | 1 | classico-cclasstrib | item NAO_IMPLEMENTADO misturado com itens válidos: totais |
| s140__classico-escopo__crt-1-reg-nulo--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-escopo | CRT x tpRegimeIBSCBS: VSN-016/017/018/019 e regimes |
| s142__classico-escopo__crt-3-reg-nulo--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-escopo | CRT x tpRegimeIBSCBS: VSN-016/017/018/019 e regimes |
| s144__classico-escopo__crt-3-reg-1--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 2 | classico-escopo | CRT x tpRegimeIBSCBS: VSN-016/017/018/019 e regimes |
| s146__classico-escopo__crt-4-reg-1--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 3 | classico-escopo | CRT x tpRegimeIBSCBS: VSN-016/017/018/019 e regimes |
| s147__classico-escopo__crt-4-reg-2--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 2 | classico-escopo | CRT x tpRegimeIBSCBS: VSN-016/017/018/019 e regimes |
| s147__classico-escopo__crt-4-reg-2--classico__rep2 | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 2 | classico-escopo | CRT x tpRegimeIBSCBS: VSN-016/017/018/019 e regimes [repetição] |
| s148__classico-escopo__crt-1-reg-1--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-escopo | CRT x tpRegimeIBSCBS: VSN-016/017/018/019 e regimes |
| s150__classico-escopo__crt-2-reg-1--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-escopo | CRT x tpRegimeIBSCBS: VSN-016/017/018/019 e regimes |
| s152__classico-escopo__crt-1-reg-3--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-escopo | CRT x tpRegimeIBSCBS: VSN-016/017/018/019 e regimes |
| s154__classico-escopo__crt-0-reg-nulo--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-escopo | CRT x tpRegimeIBSCBS: VSN-016/017/018/019 e regimes |
| s156__classico-escopo__crt-vazio-reg-nulo--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-escopo | CRT x tpRegimeIBSCBS: VSN-016/017/018/019 e regimes |
| s158__classico-escopo__crt-01-reg-nulo--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-escopo | CRT x tpRegimeIBSCBS: VSN-016/017/018/019 e regimes |
| s160__classico-escopo__crt-null-reg-nulo--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-escopo | CRT x tpRegimeIBSCBS: VSN-016/017/018/019 e regimes |
| s162__classico-escopo__crt-1-reg-_--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-escopo | CRT x tpRegimeIBSCBS: VSN-016/017/018/019 e regimes |
| s164__classico-escopo__crt-3-reg-3--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-escopo | CRT x tpRegimeIBSCBS: VSN-016/017/018/019 e regimes |
| s167__classico-tpdoc__tpdoc-55--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-tpdoc | tpDoc: suportado, sem tratamento, não suportado, não numérico (VSN-014/015) |
| s169__classico-tpdoc__tpdoc-57--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-tpdoc | tpDoc: suportado, sem tratamento, não suportado, não numérico (VSN-014/015) |
| s172__classico-tpdoc__tpdoc-93--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-tpdoc | tpDoc: suportado, sem tratamento, não suportado, não numérico (VSN-014/015) |
| s175__classico-tpdoc__tpdoc-77--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-tpdoc | tpDoc: suportado, sem tratamento, não suportado, não numérico (VSN-014/015) |
| s177__classico-tpdoc__tpdoc-95--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-tpdoc | tpDoc: suportado, sem tratamento, não suportado, não numérico (VSN-014/015) |
| s180__classico-tpdoc__tpdoc-83--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-tpdoc | tpDoc: suportado, sem tratamento, não suportado, não numérico (VSN-014/015) |
| s183__classico-tpdoc__tpdoc-76--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-tpdoc | tpDoc: suportado, sem tratamento, não suportado, não numérico (VSN-014/015) |
| s186__classico-tpdoc__tpdoc-056--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-tpdoc | tpDoc: suportado, sem tratamento, não suportado, não numérico (VSN-014/015) |
| s188__classico-tpdoc__tpdoc-55_0--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-tpdoc | tpDoc: suportado, sem tratamento, não suportado, não numérico (VSN-014/015) |
| s191__classico-tpdoc__tpdoc-_--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-tpdoc | tpDoc: suportado, sem tratamento, não suportado, não numérico (VSN-014/015) |
| s194__classico-tpdoc__tpdoc-ausente--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-tpdoc | tpDoc ausente: VSN-014 |
| s196__classico-tpdoc__tpdoc-numerico-json--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-tpdoc | tpDoc como número JSON (coerção) |
| s199__classico-tpdoc__tpdoc-55-2026--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-tpdoc | tpDoc 55 antes da vigência (2026-12-31): VSN-015 |
| s202__classico-tpdoc__tpdoc-57-ativ-05--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-tpdoc | vínculo tpDoc x atividade (29 vínculos) |
| s205__classico-tpdoc__tpdoc-93-ativ-05--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-tpdoc | vínculo tpDoc x atividade (29 vínculos) |
| s207__classico-tpdoc__tpdoc-91-ativ-07--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-tpdoc | vínculo tpDoc x atividade (29 vínculos) |
| s210__classico-tpdoc__tpdoc-57-ativ-90--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-tpdoc | vínculo tpDoc x atividade (29 vínculos) |
| s213__classico-tpdoc__tpdoc-93-ativ-90--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-tpdoc | vínculo tpDoc x atividade (29 vínculos) |
| s216__classico-data__data-2026_12_31--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-data | data do fato gerador: VSN-012 e vigência por data |
| s217__classico-data__data-2027_01_01--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-data | data do fato gerador: VSN-012 e vigência por data |
| s219__classico-data__data-2027_13_01--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-data | data do fato gerador: VSN-012 e vigência por data |
| s222__classico-data__data-20270315--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-data | data do fato gerador: VSN-012 e vigência por data |
| s225__classico-data__data-nula--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-data | data do fato gerador: VSN-012 e vigência por data |
| s228__classico-data__data-1999_01_01--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-data | data do fato gerador: VSN-012 e vigência por data |
| s231__classico-data__data-2099_12_31--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-data | data do fato gerador: VSN-012 e vigência por data |
| s234__classico-data__data-abc--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-data | data do fato gerador: VSN-012 e vigência por data |
| s237__classico-data__data-ausente--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-data | data ausente: VSN-012 |
| s240__classico-data__id-numerico--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-data | id como número JSON |
| s243__classico-atividade__ativ-10--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-atividade | cAtivSN 10 no documento admissível (anexo da tabela 8.6) |
| s245__classico-atividade__ativ-12--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-atividade | cAtivSN 12 no documento admissível (anexo da tabela 8.6) |
| s247__classico-atividade__ativ-14--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-atividade | cAtivSN 14 no documento admissível (anexo da tabela 8.6) |
| s249__classico-atividade__ativ-01--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-atividade | cAtivSN 01 no documento admissível (anexo da tabela 8.6) |
| s251__classico-atividade__ativ-03--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-atividade | cAtivSN 03 no documento admissível (anexo da tabela 8.6) |
| s253__classico-atividade__ativ-05--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-atividade | cAtivSN 05 no documento admissível (anexo da tabela 8.6) |
| s255__classico-atividade__ativ-07--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-atividade | cAtivSN 07 no documento admissível (anexo da tabela 8.6) |
| s257__classico-atividade__ativ-09--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-atividade | cAtivSN 09 no documento admissível (anexo da tabela 8.6) |
| s257__classico-atividade__ativ-09--classico__rep2 | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-atividade | cAtivSN 09 no documento admissível (anexo da tabela 8.6) [repetição] |
| s258__classico-atividade__ativ-01-em-55--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-atividade | atividade inadmissível no documento: CATIVSN_INADMISSIVEL_NO_DOCUMENTO |
| s261__classico-atividade__ativ-13-em-55--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-atividade | atividade inadmissível no documento: CATIVSN_INADMISSIVEL_NO_DOCUMENTO |
| s263__classico-atividade__ativ-9-sem-zero--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-atividade | cAtivSN: normalização (clássico só trim), desconhecido, ausente |
| s265__classico-atividade__ativ-vazio--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-atividade | cAtivSN: normalização (clássico só trim), desconhecido, ausente |
| s267__classico-atividade__ativ-espacos--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-atividade | cAtivSN: normalização (clássico só trim), desconhecido, ausente |
| s269__classico-atividade__ativ-00--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-atividade | cAtivSN: normalização (clássico só trim), desconhecido, ausente |
| s271__classico-atividade__ativ-numero-json--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-atividade | cAtivSN: normalização (clássico só trim), desconhecido, ausente |
| s273__classico-atividade__ativ-ausente--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-atividade | cAtivSN ausente: CATIVSN_AUSENTE |
| s276__classico-compragov__ente-1--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-compragov | tpEnteGov: domínio 1..4 (VSN-024) e deslocamento CBS/IBS |
| s278__classico-compragov__ente-3--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-compragov | tpEnteGov: domínio 1..4 (VSN-024) e deslocamento CBS/IBS |
| s281__classico-compragov__ente-5--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-compragov | tpEnteGov: domínio 1..4 (VSN-024) e deslocamento CBS/IBS |
| s284__classico-compragov__ente-_2_--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-compragov | tpEnteGov: domínio 1..4 (VSN-024) e deslocamento CBS/IBS |
| s287__classico-compragov__ente-numerico-json--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-compragov | tpEnteGov número JSON |
| s289__classico-compragov__ente2-2028-12-31--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-compragov | fator de transição por ano (0.00, 0.10, ..., 1.00) com ente 2 |
| s291__classico-compragov__ente2-2029-06-01--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-compragov | fator de transição por ano (0.00, 0.10, ..., 1.00) com ente 2 |
| s291__classico-compragov__ente2-2029-06-01--classico__rep2 | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-compragov | fator de transição por ano (0.00, 0.10, ..., 1.00) com ente 2 [repetição] |
| s293__classico-compragov__ente2-2031-07-01--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-compragov | fator de transição por ano (0.00, 0.10, ..., 1.00) com ente 2 |
| s296__classico-compragov__ente2-2033-03-03--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-compragov | fator de transição por ano (0.00, 0.10, ..., 1.00) com ente 2 |
| s299__classico-compragov__ente1-2027-03-15--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-compragov | União: pCBS = pCBS + pIBS, pIBS = 0 (não usa tabela) |
| s301__classico-compragov__ente1-2033-03-03--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-compragov | União: pCBS = pCBS + pIBS, pIBS = 0 (não usa tabela) |
| s304__classico-compragov__ente3-2033-03-03--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-compragov | DF usa fator de transição |
| s306__classico-compragov__ente2-crt2-2033--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-compragov | CRT 2 com ente 2 e f=1.00: pCBS 0.00 |
| s308__classico-compragov__ente2-vetor-987654--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-compragov | ente 2 em 2029-06-01 com alíquotas de 25 casas (doc 6.2) |
| s309__classico-compragov__ente1-vetor-987654--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-compragov | ente 1 em 2029-06-01 com alíquotas de 25 casas |
| s310__classico-compragov__ente2-so-pcbs--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-compragov | ente 2 com só pCBSSN (pIBS ausente tpRBSN 0) |
| s313__classico-compragov__ente-invalido-data-2026--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 2 | classico-compragov | tpEnteGov inválido e data pré-vigência |
| s314__classico-nomenclatura__ncm-valido--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-nomenclatura | validarEstrutural: VSN-041/049/050/051 e formato |
| s316__classico-nomenclatura__nbs-valido--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-nomenclatura | validarEstrutural: VSN-041/049/050/051 e formato |
| s318__classico-nomenclatura__ambos--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-nomenclatura | validarEstrutural: VSN-041/049/050/051 e formato |
| s320__classico-nomenclatura__ncm-9--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-nomenclatura | validarEstrutural: VSN-041/049/050/051 e formato |
| s322__classico-nomenclatura__ncm-inexistente--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-nomenclatura | validarEstrutural: VSN-041/049/050/051 e formato |
| s324__classico-nomenclatura__ncm-espaco--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-nomenclatura | validarEstrutural: VSN-041/049/050/051 e formato |
| s326__classico-nomenclatura__nbs-10--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-nomenclatura | validarEstrutural: VSN-041/049/050/051 e formato |
| s328__classico-nomenclatura__nbs-inexistente--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-nomenclatura | validarEstrutural: VSN-041/049/050/051 e formato |
| s330__classico-nomenclatura__ncm-zero-00--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-nomenclatura | validarEstrutural: VSN-041/049/050/051 e formato |
| s332__classico-nomenclatura__ncm-vazio--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-nomenclatura | validarEstrutural: VSN-041/049/050/051 e formato |
| s334__classico-nomenclatura__ncm-nulo--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-nomenclatura | validarEstrutural: VSN-041/049/050/051 e formato |
| s336__classico-nomenclatura__ncm-inicio-zero--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-nomenclatura | validarEstrutural: VSN-041/049/050/051 e formato |
| s338__classico-nomenclatura__cclass-200002-tpdoc-55-ncm--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-nomenclatura | validarPorClassificacao: obrigatoriedade/aplicabilidade por classificação |
| s340__classico-nomenclatura__cclass-200002-tpdoc-55-nbs--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-nomenclatura | validarPorClassificacao: obrigatoriedade/aplicabilidade por classificação |
| s342__classico-nomenclatura__cclass-200021-tpdoc-91-sem--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-nomenclatura | validarPorClassificacao: obrigatoriedade/aplicabilidade por classificação |
| s344__classico-nomenclatura__cclass-200038-tpdoc-55-ncm--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-nomenclatura | validarPorClassificacao: obrigatoriedade/aplicabilidade por classificação |
| s346__classico-nomenclatura__cclass-200038-tpdoc-55-ncm--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-nomenclatura | validarPorClassificacao: obrigatoriedade/aplicabilidade por classificação |
| s348__classico-nomenclatura__nbs-nfse-410001--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-nomenclatura | cClassTrib 410001 (NBS ou NCM) com NBS na NFS-e |
| s351__classico-itens__dois-itens--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 2 | 0 | classico-itens | itens múltiplos: totais |
| s353__classico-itens__numeros-repetidos--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 2 | 0 | classico-itens | numero repetido: ordenação estável |
| s355__classico-itens__numero-zero--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-itens | numero (Integer): coerção e tipos |
| s357__classico-itens__numero-string--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-itens | numero (Integer): coerção e tipos |
| s359__classico-itens__numero-decimal--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-itens | numero (Integer): coerção e tipos |
| s361__classico-itens__numero-nulo--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 1 | classico-itens | numero (Integer): coerção e tipos |
| s364__classico-itens__itens-nulo--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | classico-itens | itens null: VSN-011 |
| s366__classico-itens__itens-objeto--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 400 |  | 1 | classico-itens | itens como objeto: 400 |
| s368__classico-itens__itens-numeros--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 400 |  | 1 | classico-itens | itens com elementos escalares: 400 |
| s369__classico-itens__item-null--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 500 |  | 1 | classico-itens | elemento null em itens: 500 (NPE) |
| s371__classico-itens__item-campos-desconhecidos--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | classico-itens | campos desconhecidos ignorados |
| s373__classico-itens__item-inadmissivel-e-ok--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 2 | 0 | classico-itens | NAO_CALCULADO + CALCULADO: totais só somam o que calcula |
| s375__classico-itens__itens-300--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 300 | 0 | classico-itens | 300 itens |
| s376__classico-itens__todos-erros--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 7 | classico-itens | item com todos os erros possíveis acumulados |
| s379__http-estrutura__corpo-vazio--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 400 |  | 1 | http-estrutura | POST sem corpo: 400 mensagem incompreensível |
| s381__http-estrutura__ct-text-plain--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 415 |  | 1 | http-estrutura | Content-Type text/plain: 415 |
| s383__http-estrutura__ct-form--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 415 |  | 1 | http-estrutura | Content-Type x-www-form-urlencoded: 415 |
| s387__http-estrutura__ct-json-maiusculo--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | http-estrutura | Content-Type APPLICATION/JSON (case-insensitive) |
| s390__http-estrutura__ct-star-json--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 415 |  | 1 | http-estrutura | Content-Type application/*+json |
| s394__http-estrutura__json-comentario--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 400 |  | 1 | http-estrutura | JSON com comentário: 400 |
| s397__http-estrutura__json-null--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 400 |  | 1 | http-estrutura | corpo null |
| s401__http-estrutura__json-objeto-vazio--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 6 | http-estrutura | corpo {}: todos os erros globais |
| s402__http-estrutura__json-lixo-apos--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 200 | 1 | 0 | http-estrutura | JSON válido seguido de lixo |
| s406__http-estrutura__json-utf8-invalido--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 400 |  | 1 | http-estrutura | bytes UTF-8 inválidos em string |
| s409__http-estrutura__json-campo-minusculo-crt--classico | POST `/api/calculadora/observabilidade/simples-nacional` | 422 |  | 1 | http-estrutura | campo crt minúsculo ignorado |
| s412__http-estrutura__metodo-get--classico | GET `/api/calculadora/observabilidade/simples-nacional` | 405 |  | 1 | http-estrutura | método GET na rota de cálculo: 405 e cabeçalho Allow |
| s414__http-estrutura__metodo-delete--classico | DELETE `/api/calculadora/observabilidade/simples-nacional` | 405 |  | 1 | http-estrutura | método DELETE na rota de cálculo: 405 e cabeçalho Allow |
| s417__http-estrutura__corpo-vazio--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 400 |  | 1 | http-estrutura | POST sem corpo: 400 mensagem incompreensível |
| s421__http-estrutura__ct-form--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 415 |  | 1 | http-estrutura | Content-Type x-www-form-urlencoded: 415 |
| s425__http-estrutura__ct-json-maiusculo--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | http-estrutura | Content-Type APPLICATION/JSON (case-insensitive) |
| s428__http-estrutura__ct-star-json--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 415 |  | 1 | http-estrutura | Content-Type application/*+json |
| s432__http-estrutura__json-comentario--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 400 |  | 1 | http-estrutura | JSON com comentário: 400 |
| s435__http-estrutura__json-null--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 400 |  | 1 | http-estrutura | corpo null |
| s439__http-estrutura__json-objeto-vazio--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 5 | http-estrutura | corpo {}: todos os erros globais |
| s440__http-estrutura__json-lixo-apos--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | http-estrutura | JSON válido seguido de lixo |
| s444__http-estrutura__json-utf8-invalido--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 400 |  | 1 | http-estrutura | bytes UTF-8 inválidos em string |
| s447__http-estrutura__json-campo-minusculo-crt--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | http-estrutura | campo crt minúsculo ignorado |
| s451__http-estrutura__metodo-put--nao-assistido | PUT `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 405 |  | 1 | http-estrutura | método PUT na rota de cálculo: 405 e cabeçalho Allow |
| s454__http-estrutura__metodo-options--nao-assistido | OPTIONS `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 |  | 0 | http-estrutura | método OPTIONS na rota de cálculo: 405 e cabeçalho Allow [corpo vazio] |
| s458__http-estrutura__rota-inexistente-post--api-calculadora-observabilidad | POST `/api/calculadora/observabilidade/simples-nacional/xyz` | 404 |  | 1 | http-estrutura | POST em rota inexistente |
| s462__na-crt__crt-1-reg-nulo--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-crt | CRT x tpRegimeIBSCBS no nao-assistido: regime (SN_PLENO/SUBLIMITE/PENDENTE/SOMENTE_RECEITA) e erros |
| s463__na-crt__crt-2-reg-nulo--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-crt | CRT x tpRegimeIBSCBS no nao-assistido: regime (SN_PLENO/SUBLIMITE/PENDENTE/SOMENTE_RECEITA) e erros |
| s464__na-crt__crt-3-reg-2--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-crt | CRT x tpRegimeIBSCBS no nao-assistido: regime (SN_PLENO/SUBLIMITE/PENDENTE/SOMENTE_RECEITA) e erros |
| s465__na-crt__crt-1-reg-1--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-crt | CRT x tpRegimeIBSCBS no nao-assistido: regime (SN_PLENO/SUBLIMITE/PENDENTE/SOMENTE_RECEITA) e erros |
| s465__na-crt__crt-1-reg-1--nao-assistido__rep2 | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-crt | CRT x tpRegimeIBSCBS no nao-assistido: regime (SN_PLENO/SUBLIMITE/PENDENTE/SOMENTE_RECEITA) e erros [repetição] |
| s467__na-crt__crt-3-reg-nulo--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-crt | CRT x tpRegimeIBSCBS no nao-assistido: regime (SN_PLENO/SUBLIMITE/PENDENTE/SOMENTE_RECEITA) e erros |
| s468__na-crt__crt-4-reg-nulo--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-crt | CRT x tpRegimeIBSCBS no nao-assistido: regime (SN_PLENO/SUBLIMITE/PENDENTE/SOMENTE_RECEITA) e erros |
| s470__na-crt__crt-4-reg-2--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-crt | CRT x tpRegimeIBSCBS no nao-assistido: regime (SN_PLENO/SUBLIMITE/PENDENTE/SOMENTE_RECEITA) e erros |
| s471__na-crt__crt-1-reg-2--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-crt | CRT x tpRegimeIBSCBS no nao-assistido: regime (SN_PLENO/SUBLIMITE/PENDENTE/SOMENTE_RECEITA) e erros |
| s472__na-crt__crt-2-reg-2--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-crt | CRT x tpRegimeIBSCBS no nao-assistido: regime (SN_PLENO/SUBLIMITE/PENDENTE/SOMENTE_RECEITA) e erros |
| s473__na-crt__crt-3-reg-1--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-crt | CRT x tpRegimeIBSCBS no nao-assistido: regime (SN_PLENO/SUBLIMITE/PENDENTE/SOMENTE_RECEITA) e erros |
| s475__na-crt__crt-null-reg-nulo--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-crt | CRT x tpRegimeIBSCBS no nao-assistido: regime (SN_PLENO/SUBLIMITE/PENDENTE/SOMENTE_RECEITA) e erros |
| s476__na-crt__crt-abc-reg-nulo--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-crt | CRT x tpRegimeIBSCBS no nao-assistido: regime (SN_PLENO/SUBLIMITE/PENDENTE/SOMENTE_RECEITA) e erros |
| s478__na-tpdoc__tpdoc-55--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-tpdoc | tpDoc na família CRT: habilitação por documento |
| s483__na-tpdoc__tpdoc-93--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 1 | na-tpdoc | tpDoc na família CRT: habilitação por documento |
| s488__na-tpdoc__tpdoc-96--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-tpdoc | tpDoc na família CRT: habilitação por documento |
| s493__na-tpdoc__tpdoc-vazio--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-tpdoc | tpDoc na família CRT: habilitação por documento |
| s498__na-tpdoc__tpdoc-77-data-invalida--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-tpdoc | tpDoc sem tratamento com data inválida |
| s499__na-tpdoc__corpo-vazio-objeto--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 5 | na-tpdoc | {} no nao-assistido: ordem dos erros globais (tpDoc após itens) |
| s500__na-tpdoc__erros-globais-todos--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 6 | na-tpdoc | id/versão/data/tpEnteGov/itens/tpDoc acumulados |
| s501__na-tpdoc__data-2026_12_31--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-tpdoc | data no nao-assistido |
| s507__na-vocabulario__crt-com-opsimpnac--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 3 | na-vocabulario | família CRT com opSimpNac/regAp*: VSN-033 |
| s508__na-vocabulario__crt-com-opsimpnac-so--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-vocabulario | família CRT só com opSimpNac: VSN-033 |
| s509__na-vocabulario__nfse-com-crt--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-vocabulario | NFS-e com CRT: VSN-033 |
| s510__na-vocabulario__nfse-com-tpregime--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-vocabulario | NFS-e com tpRegimeIBSCBS: VSN-033 |
| s511__na-vocabulario__nfse-crt-tpregime-opsimpnac-2-itens--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 4 | na-vocabulario | combinação de erros NFS-e (doc 11.6): VSN-033, 031, 032, 034 |
| s512__na-aliquotas__sem-aliquotas-efetivas--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-aliquotas | aliquotasEfetivas ausente: VSN-039 |
| s513__na-aliquotas__aliquotas-nulas--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-aliquotas | aliquotasEfetivas null: VSN-039 |
| s515__na-aliquotas__aliquotas-string--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 400 |  | 1 | na-aliquotas | aliquotasEfetivas como string: 400 |
| s517__na-aliquotas__sem-aliquotas-somente-receita--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-aliquotas | SOMENTE_RECEITA dispensa aliquotasEfetivas |
| s519__na-aliquotas__somente-receita-tprbsn-varios--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 3 | 0 | na-aliquotas | SOMENTE_RECEITA com 3 itens de tpRBSN diferentes: total só vRBSNtot |
| s521__na-aliquotas__fator-r-ausente--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-aliquotas | linha de alíquotas efetivas: fatorR, impedimento, formato por anexo (VSN-005/007) |
| s523__na-aliquotas__impedimento-true--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-aliquotas | linha de alíquotas efetivas: fatorR, impedimento, formato por anexo (VSN-005/007) |
| s525__na-aliquotas__fator-r-string--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-aliquotas | linha de alíquotas efetivas: fatorR, impedimento, formato por anexo (VSN-005/007) |
| s527__na-aliquotas__anexoI-sem-ibs--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 1 | na-aliquotas | linha de alíquotas efetivas: fatorR, impedimento, formato por anexo (VSN-005/007) |
| s529__na-aliquotas__anexoI-vazio--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 2 | na-aliquotas | linha de alíquotas efetivas: fatorR, impedimento, formato por anexo (VSN-005/007) |
| s531__na-aliquotas__anexoI-ausente--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 2 | na-aliquotas | linha de alíquotas efetivas: fatorR, impedimento, formato por anexo (VSN-005/007) |
| s533__na-aliquotas__anexoI-letras--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 2 | na-aliquotas | linha de alíquotas efetivas: fatorR, impedimento, formato por anexo (VSN-005/007) |
| s533__na-aliquotas__anexoI-letras--nao-assistido__rep2 | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 2 | na-aliquotas | linha de alíquotas efetivas: fatorR, impedimento, formato por anexo (VSN-005/007) [repetição] |
| s534__na-aliquotas__anexoI-35-casas--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-aliquotas | linha de alíquotas efetivas: fatorR, impedimento, formato por anexo (VSN-005/007) |
| s536__na-aliquotas__anexoII-letras--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 2 | na-aliquotas | linha de alíquotas efetivas: fatorR, impedimento, formato por anexo (VSN-005/007) |
| s538__na-aliquotas__anexoIV-letras--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 2 | na-aliquotas | linha de alíquotas efetivas: fatorR, impedimento, formato por anexo (VSN-005/007) |
| s540__na-aliquotas__anexoIII-sem-letras--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 2 | na-aliquotas | linha de alíquotas efetivas: fatorR, impedimento, formato por anexo (VSN-005/007) |
| s542__na-aliquotas__anexoV-sem-letras--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-aliquotas | linha de alíquotas efetivas: fatorR, impedimento, formato por anexo (VSN-005/007) |
| s544__na-aliquotas__anexoVI-desconhecido--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-aliquotas | linha de alíquotas efetivas: fatorR, impedimento, formato por anexo (VSN-005/007) |
| s546__na-atividade-crt__ativ-90-doc-55--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-atividade-crt | resolução do anexo na família CRT (I, II, III) e atividade 90 |
| s547__na-atividade-crt__ativ-01-doc-55--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-atividade-crt | resolução do anexo na família CRT (I, II, III) e atividade 90 |
| s549__na-atividade-crt__ativ-03-doc-55--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-atividade-crt | resolução do anexo na família CRT (I, II, III) e atividade 90 |
| s550__na-atividade-crt__ativ-04-doc-55--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-atividade-crt | resolução do anexo na família CRT (I, II, III) e atividade 90 |
| s552__na-atividade-crt__ativ-06-doc-62--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-atividade-crt | resolução do anexo na família CRT (I, II, III) e atividade 90 |
| s554__na-atividade-crt__ativ-77--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-atividade-crt | atividade desconhecida: ATIVIDADE_DESCONHECIDA |
| s555__na-atividade-crt__ativ-ausente--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-atividade-crt | cAtivSN ausente: CATIVSN_AUSENTE |
| s557__na-atividade-crt__ativ-01-vis--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-atividade-crt | vIS na família CRT entra no totalItem |
| s559__na-tprbsn__tprbsn-0-crt1--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-tprbsn | tpRBSN 0 no nao-assistido (crt1) |
| s560__na-tprbsn__tprbsn-0-crt2--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-tprbsn | tpRBSN 0 no nao-assistido (crt2) |
| s562__na-tprbsn__tprbsn-1-crt1--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-tprbsn | tpRBSN 1 no nao-assistido (crt1) |
| s563__na-tprbsn__tprbsn-1-crt2--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-tprbsn | tpRBSN 1 no nao-assistido (crt2) |
| s565__na-tprbsn__tprbsn-2-crt1--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-tprbsn | tpRBSN 2 no nao-assistido (crt1) |
| s566__na-tprbsn__tprbsn-2-crt2--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-tprbsn | tpRBSN 2 no nao-assistido (crt2) |
| s568__na-tprbsn__tprbsn-3-crt1--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-tprbsn | tpRBSN 3 no nao-assistido (crt1) |
| s569__na-tprbsn__tprbsn-3-crt2--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-tprbsn | tpRBSN 3 no nao-assistido (crt2) |
| s571__na-tprbsn__tprbsn-4-crt1--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-tprbsn | tpRBSN 4 no nao-assistido (crt1) |
| s572__na-tprbsn__tprbsn-4-crt2--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-tprbsn | tpRBSN 4 no nao-assistido (crt2) |
| s574__na-tprbsn__tprbsn-9-crt1--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-tprbsn | tpRBSN 9 no nao-assistido (crt1) |
| s575__na-tprbsn__tprbsn-9-crt2--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-tprbsn | tpRBSN 9 no nao-assistido (crt2) |
| s577__na-compragov__ente-1--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-compragov | compra governamental no nao-assistido |
| s578__na-compragov__ente-2--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-compragov | compra governamental no nao-assistido |
| s580__na-compragov__ente-4--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-compragov | compra governamental no nao-assistido |
| s581__na-compragov__ente-9--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-compragov | compra governamental no nao-assistido |
| s583__na-compragov__ente2-2028-12-31--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-compragov | fator por ano no nao-assistido |
| s584__na-compragov__ente2-2030-01-01--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-compragov | fator por ano no nao-assistido |
| s586__na-nfse-regime__op3-ibs1-trib1--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-regime | enquadramento NFS-e: (opSimpNac, regApIBSCBSSN) e regApTribSN → regime / ISS fora do Simples |
| s588__na-nfse-regime__op3-ibs1-trib3--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-regime | enquadramento NFS-e: (opSimpNac, regApIBSCBSSN) e regApTribSN → regime / ISS fora do Simples |
| s589__na-nfse-regime__op3-ibs2-trib1--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-regime | enquadramento NFS-e: (opSimpNac, regApIBSCBSSN) e regApTribSN → regime / ISS fora do Simples |
| s589__na-nfse-regime__op3-ibs2-trib1--nao-assistido__rep2 | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-regime | enquadramento NFS-e: (opSimpNac, regApIBSCBSSN) e regApTribSN → regime / ISS fora do Simples [repetição] |
| s591__na-nfse-regime__op3-ibs2-trib3--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-regime | enquadramento NFS-e: (opSimpNac, regApIBSCBSSN) e regApTribSN → regime / ISS fora do Simples |
| s593__na-nfse-regime__op3-ibs3-trib2--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-regime | enquadramento NFS-e: (opSimpNac, regApIBSCBSSN) e regApTribSN → regime / ISS fora do Simples |
| s595__na-nfse-regime__op4-ibs1-trib1--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-regime | enquadramento NFS-e: (opSimpNac, regApIBSCBSSN) e regApTribSN → regime / ISS fora do Simples |
| s597__na-nfse-regime__op4-ibs1-trib3--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-regime | enquadramento NFS-e: (opSimpNac, regApIBSCBSSN) e regApTribSN → regime / ISS fora do Simples |
| s599__na-nfse-regime__op4-ibs2-trib2--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-regime | enquadramento NFS-e: (opSimpNac, regApIBSCBSSN) e regApTribSN → regime / ISS fora do Simples |
| s601__na-nfse-regime__op4-ibs3-trib1--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-regime | enquadramento NFS-e: (opSimpNac, regApIBSCBSSN) e regApTribSN → regime / ISS fora do Simples |
| s604__na-nfse-regime__op1--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-nfse-regime | opSimpNac/regApIBSCBSSN/regApTribSN: VSN-019/030/031/032 |
| s606__na-nfse-regime__op1-com-regap--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 2 | na-nfse-regime | opSimpNac/regApIBSCBSSN/regApTribSN: VSN-019/030/031/032 |
| s608__na-nfse-regime__op0--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-nfse-regime | opSimpNac/regApIBSCBSSN/regApTribSN: VSN-019/030/031/032 |
| s610__na-nfse-regime__op-abc--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-nfse-regime | opSimpNac/regApIBSCBSSN/regApTribSN: VSN-019/030/031/032 |
| s612__na-nfse-regime__op-ausente--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-nfse-regime | opSimpNac/regApIBSCBSSN/regApTribSN: VSN-019/030/031/032 |
| s614__na-nfse-regime__op3-sem-ibs--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-nfse-regime | opSimpNac/regApIBSCBSSN/regApTribSN: VSN-019/030/031/032 |
| s616__na-nfse-regime__op3-ibs0--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-nfse-regime | opSimpNac/regApIBSCBSSN/regApTribSN: VSN-019/030/031/032 |
| s618__na-nfse-regime__op3-trib0--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-nfse-regime | opSimpNac/regApIBSCBSSN/regApTribSN: VSN-019/030/031/032 |
| s621__na-nfse-regime__op3-trib-abc--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-nfse-regime | opSimpNac/regApIBSCBSSN/regApTribSN: VSN-019/030/031/032 |
| s623__na-nfse-regime__op-numero-json--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-regime | opSimpNac/regApIBSCBSSN/regApTribSN: VSN-019/030/031/032 |
| s625__na-nfse-regime__sem-itens-vazios--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-nfse-regime | NFS-e sem itens |
| s627__na-nfse-regime__tres-itens--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-nfse-regime | NFS-e com 3 itens: VSN-034 |
| s629__na-nfse-regime__item-vazio--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 3 | na-nfse-regime | NFS-e com item {} |
| s631__na-nfse-regime__nfse-2026--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-nfse-regime | NFS-e antes de 2027 |
| s633__na-nfse-regime__nfse-regap2-trib1--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-regime | regApIBSCBSSN=2 com regApTribSN=1: aviso incoerente |
| s636__na-escolha-par__padrao-ativ-07--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | PADRAO / ramo base da atividade 07 (anexo III/IV) |
| s636__na-escolha-par__padrao-ativ-07--nao-assistido__rep2 | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | PADRAO / ramo base da atividade 07 (anexo III/IV) [repetição] |
| s637__na-escolha-par__padrao-ativ-08--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | PADRAO / ramo base da atividade 08 (anexo III/IV) |
| s638__na-escolha-par__padrao-ativ-09--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | PADRAO / ramo base da atividade 09 (anexo III/V) |
| s640__na-escolha-par__padrao-ativ-11--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | PADRAO / ramo base da atividade 11 (anexo III/IV) |
| s643__na-escolha-par__padrao-ativ-14--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | PADRAO / ramo base da atividade 14 (anexo III/IV) |
| s645__na-escolha-par__fatorr-true-ativ-09--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | fator R decide III x V na atividade 09 (VSN-040 se ausente) |
| s646__na-escolha-par__fatorr-false-ativ-09--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | fator R decide III x V na atividade 09 (VSN-040 se ausente) |
| s647__na-escolha-par__fatorr-null-ativ-09--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 1 | na-escolha-par | fator R decide III x V na atividade 09 (VSN-040 se ausente) |
| s648__na-escolha-par__fatorr-ausente-ativ-07--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | fatorR irrelevante fora da 09 |
| s649__na-escolha-par__fatorr-ausente-tprbsn0--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 1 | na-escolha-par | FATOR_R_AUSENTE mesmo com tpRBSN sem alíquota |
| s650__na-escolha-par__ativ-9-sem-zero--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | cAtivSN "9" normalizado para 09 |
| s653__na-escolha-par__tribissqn-3--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | tribISSQN: 1=padrão, 2..4=ISS_NAO_INCIDE, fora do domínio VSN-036 |
| s656__na-escolha-par__tribissqn-5--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 1 | na-escolha-par | tribISSQN: 1=padrão, 2..4=ISS_NAO_INCIDE, fora do domínio VSN-036 |
| s658__na-escolha-par__tribissqn-vazio--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 1 | na-escolha-par | tribISSQN: 1=padrão, 2..4=ISS_NAO_INCIDE, fora do domínio VSN-036 |
| s661__na-escolha-par__tribissqn-ausente-08--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | tribISSQN ausente sem issNoSimples (atividade 08) |
| s664__na-escolha-par__tpret-3--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | tpRetISSQN: 2/3=ISS_RETIDO, fora de 1..3 VSN-037 |
| s666__na-escolha-par__tpret-4--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 1 | na-escolha-par | tpRetISSQN: 2/3=ISS_RETIDO, fora de 1..3 VSN-037 |
| s669__na-escolha-par__tpret-com-trib2--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | tpRetISSQN com tribISSQN 2: desconsiderado (E0580) |
| s671__na-escolha-par__tpbm-1-ativ-12--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | tpBM: 1=ISENCAO_MUNICIPAL, desconsiderado sem admiteBeneficioMunicipal (E0536), fora de 1..4 VSN-038 |
| s674__na-escolha-par__tpbm-4-ativ-12--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | tpBM: 1=ISENCAO_MUNICIPAL, desconsiderado sem admiteBeneficioMunicipal (E0536), fora de 1..4 VSN-038 |
| s677__na-escolha-par__tpbm-2-ativ-13--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | tpBM: 1=ISENCAO_MUNICIPAL, desconsiderado sem admiteBeneficioMunicipal (E0536), fora de 1..4 VSN-038 |
| s679__na-escolha-par__tpbm-4-ativ-13--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | tpBM: 1=ISENCAO_MUNICIPAL, desconsiderado sem admiteBeneficioMunicipal (E0536), fora de 1..4 VSN-038 |
| s682__na-escolha-par__tpbm-2-ativ-07--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | tpBM: 1=ISENCAO_MUNICIPAL, desconsiderado sem admiteBeneficioMunicipal (E0536), fora de 1..4 VSN-038 |
| s685__na-escolha-par__tpbm-9-ativ-07--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | tpBM: 1=ISENCAO_MUNICIPAL, desconsiderado sem admiteBeneficioMunicipal (E0536), fora de 1..4 VSN-038 |
| s687__na-escolha-par__tpbm-2-ativ-08--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | tpBM: 1=ISENCAO_MUNICIPAL, desconsiderado sem admiteBeneficioMunicipal (E0536), fora de 1..4 VSN-038 |
| s690__na-escolha-par__tpbm-9-ativ-08--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | tpBM: 1=ISENCAO_MUNICIPAL, desconsiderado sem admiteBeneficioMunicipal (E0536), fora de 1..4 VSN-038 |
| s691__na-escolha-par__tpbm-1-tpret-2-ativ-12--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | tpBM 1 com tpRetISSQN 2: aviso E0594, vale isenção |
| s694__na-escolha-par__tpbm-abc--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 1 | na-escolha-par | tpBM não numérico: VSN-038 |
| s696__na-escolha-par__tpbm-1-tribissqn-2--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | tpBM 1 com tribISSQN 2 na atividade 12: ordem NAO_INCIDE antes de ISENCAO |
| s699__na-escolha-par__par-sem-so-cbs-nao-incide--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 1 | na-escolha-par | idem, regra ISS_NAO_INCIDE (sem redistribuição) |
| s701__na-escolha-par__par-sem-so-ibs-nao-incide--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 1 | na-escolha-par | idem, regra ISS_NAO_INCIDE (sem redistribuição) |
| s704__na-escolha-par__par-sem-ausente-padrao--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | par com/sem redistribuição e alíquotas ausentes (VSN-004/006 com caminho) |
| s707__na-escolha-par__par-com-sem-cbs-nao-incide--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | idem, regra ISS_NAO_INCIDE (sem redistribuição) |
| s709__na-escolha-par__par-com-sem-ibs-nao-incide--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | idem, regra ISS_NAO_INCIDE (sem redistribuição) |
| s712__na-escolha-par__anexoIII-nulo-padrao--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 2 | na-escolha-par | par com/sem redistribuição e alíquotas ausentes (VSN-004/006 com caminho) |
| s715__na-escolha-par__anexoV-fora-simples--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | anexo V com ISS fora do Simples sem par sem |
| s717__na-escolha-par__anexoIV-isencao--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | anexo IV com isenção (tpBM 1 na 13) |
| s720__na-escolha-par__ativ-11-retido--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-escolha-par | atividade 11 (sem ISS) com retenção |
| s723__na-iss-crt__crt-iss-tribissqn--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-iss-crt | campos de ISS na família CRT: desconsiderados com aviso |
| s724__na-iss-crt__crt-iss-tpret--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-iss-crt | campos de ISS na família CRT: desconsiderados com aviso |
| s725__na-iss-crt__crt-iss-tpbm--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-iss-crt | campos de ISS na família CRT: desconsiderados com aviso |
| s726__na-iss-crt__crt-iss-os-tres--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-iss-crt | campos de ISS na família CRT: desconsiderados com aviso |
| s728__na-nfse-item__vis-0--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-item | IS não admitido na NFS-e: zero ou ausente; VSN-035/003 |
| s730__na-nfse-item__vis-10_00--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 1 | na-nfse-item | IS não admitido na NFS-e: zero ou ausente; VSN-035/003 |
| s732__na-nfse-item__vis-abc--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 1 | na-nfse-item | IS não admitido na NFS-e: zero ou ausente; VSN-035/003 |
| s734__na-nfse-item__vis-1_234--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 1 | na-nfse-item | IS não admitido na NFS-e: zero ou ausente; VSN-035/003 |
| s737__na-nfse-item__base-333-33--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-item | baseCalculo na NFS-e (alíquota arredondada a 2 casas) |
| s737__na-nfse-item__base-333-33--nao-assistido__rep2 | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-item | baseCalculo na NFS-e (alíquota arredondada a 2 casas) [repetição] |
| s738__na-nfse-item__base-10000--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-item | baseCalculo na NFS-e (alíquota arredondada a 2 casas) |
| s740__na-nfse-item__base-14-int--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 1 | na-nfse-item | baseCalculo na NFS-e (alíquota arredondada a 2 casas) |
| s742__na-nfse-item__base-letras--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 1 | na-nfse-item | baseCalculo na NFS-e (alíquota arredondada a 2 casas) |
| s745__na-nfse-item__base-sublimite--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-item | baseCalculo na NFS-e (alíquota arredondada a 2 casas) |
| s747__na-nfse-item__base-ausente--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 1 | na-nfse-item | baseCalculo ausente na NFS-e |
| s749__na-nfse-item__tprbsn-1--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-item | tpRBSN 1 no vocabulário NFSE (só 1 exige alíquota) |
| s751__na-nfse-item__tprbsn-3--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-item | tpRBSN 3 no vocabulário NFSE (só 1 exige alíquota) |
| s754__na-nfse-item__cclass-820001-tprbsn9--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-item | cClassTrib na NFS-e: tpRBSN, nomenclatura e não implementado |
| s756__na-nfse-item__cclass-200021-nbs--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-item | cClassTrib na NFS-e: tpRBSN, nomenclatura e não implementado |
| s758__na-nfse-item__cclass-010002-nbs--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-item | cClassTrib na NFS-e: tpRBSN, nomenclatura e não implementado |
| s761__na-nfse-item__cclass-820006-tprbsn0--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-item | cClassTrib na NFS-e: tpRBSN, nomenclatura e não implementado |
| s763__na-nfse-item__cclass-620001-nao-impl--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 1 | na-nfse-item | cClassTrib na NFS-e: tpRBSN, nomenclatura e não implementado |
| s765__na-nfse-item__cclass-200004-ncm--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 1 | na-nfse-item | cClassTrib na NFS-e: tpRBSN, nomenclatura e não implementado |
| s768__na-nfse-item__nomenclatura-ambos--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 1 | na-nfse-item | NCM/NBS na NFS-e |
| s770__na-nfse-item__nomenclatura-nbs-inexistente--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 1 | na-nfse-item | NCM/NBS na NFS-e |
| s772__na-nfse-item__nomenclatura-nbs-alias--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-item | NCM/NBS na NFS-e |
| s774__na-nfse-item__ente-2--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-item | compra governamental na NFS-e (alíquotas 2 casas após transformação) |
| s777__na-nfse-item__ente-7--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-nfse-item | compra governamental na NFS-e (alíquotas 2 casas após transformação) |
| s779__na-nfse-item__ente2-2027-03-15--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-item | fator de transição por ano na NFS-e |
| s781__na-nfse-item__ente2-2030-01-01--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-item | fator de transição por ano na NFS-e |
| s784__na-nfse-item__arredonda-2-casas--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-item | arredondamento 2 casas HALF_EVEN da alíquota (2.2154→2.22; 0.0257→0.03) |
| s786__na-nfse-item__arredonda-meio-2--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-item | alíquota x.xx5 com 34 casas |
| s788__na-nfse-item__numero-2--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-nfse-item | NFS-e item numero 2: nObj |
| s791__na-itens-crt__tres-itens-atividades--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 4 | 0 | na-itens-crt | itens múltiplos CRT com atividades 01..04 e totais |
| s792__na-itens-crt__itens-ordem-invertida--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 2 | 0 | na-itens-crt | reordenação por nObj; resolução na ordem de entrada |
| s794__na-itens-crt__itens-60--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 60 | 0 | na-itens-crt | 60 itens no nao-assistido |
| s795__na-itens-crt__misto-erro-ok--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 2 | 1 | na-itens-crt | item com erro e item ok |
| s797__na-itens-crt__nomenclatura-ncm--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 0 | na-itens-crt | NCM no nao-assistido (CRT) |
| s798__na-itens-crt__nomenclatura-ambos--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 1 | na-itens-crt | NCM e NBS juntos: VSN-041 |
| s800__na-itens-crt__cclass-desconhecido--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 200 | 1 | 1 | na-itens-crt | cClassTrib desconhecido |
| s801__na-itens-crt__erro-global-e-aliquota-invalida--nao-assistido | POST `/api/calculadora/observabilidade/simples-nacional/nao-assistido` | 422 |  | 1 | na-itens-crt | erro global VSN-012 e alíquota inválida: só o global |
| s803__get-erros__vsn-000--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-000` | 200 |  | 0 | get-erros | catálogo VSN: código existente |
| s804__get-erros__vsn-001--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-001` | 200 |  | 0 | get-erros | catálogo VSN: código existente |
| s804__get-erros__vsn-001--erros__rep2 | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-001` | 200 |  | 0 | get-erros | catálogo VSN: código existente [repetição] |
| s806__get-erros__vsn-003--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-003` | 200 |  | 0 | get-erros | catálogo VSN: código existente |
| s809__get-erros__vsn-006--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-006` | 200 |  | 0 | get-erros | catálogo VSN: código existente |
| s811__get-erros__vsn-008--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-008` | 404 |  | 0 | get-erros | catálogo VSN: código aposentado/inexistente (404 sem corpo) [corpo vazio] |
| s812__get-erros__vsn-009--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-009` | 404 |  | 0 | get-erros | catálogo VSN: código aposentado/inexistente (404 sem corpo) [corpo vazio] |
| s814__get-erros__vsn-011--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-011` | 200 |  | 0 | get-erros | catálogo VSN: código existente |
| s816__get-erros__vsn-013--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-013` | 200 |  | 0 | get-erros | catálogo VSN: código existente |
| s819__get-erros__vsn-016--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-016` | 200 |  | 0 | get-erros | catálogo VSN: código existente |
| s822__get-erros__vsn-019--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-019` | 200 |  | 0 | get-erros | catálogo VSN: código existente |
| s825__get-erros__vsn-022--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-022` | 200 |  | 0 | get-erros | catálogo VSN: código existente |
| s827__get-erros__vsn-024--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-024` | 200 |  | 0 | get-erros | catálogo VSN: código existente |
| s830__get-erros__vsn-027--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-027` | 200 |  | 0 | get-erros | catálogo VSN: código existente |
| s830__get-erros__vsn-027--erros__rep2 | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-027` | 200 |  | 0 | get-erros | catálogo VSN: código existente [repetição] |
| s831__get-erros__vsn-028--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-028` | 200 |  | 0 | get-erros | catálogo VSN: código existente |
| s834__get-erros__vsn-031--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-031` | 200 |  | 0 | get-erros | catálogo VSN: código existente |
| s837__get-erros__vsn-034--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-034` | 200 |  | 0 | get-erros | catálogo VSN: código existente |
| s839__get-erros__vsn-036--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-036` | 200 |  | 0 | get-erros | catálogo VSN: código existente |
| s842__get-erros__vsn-039--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-039` | 200 |  | 0 | get-erros | catálogo VSN: código existente |
| s843__get-erros__vsn-040--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-040` | 200 |  | 0 | get-erros | catálogo VSN: código existente |
| s843__get-erros__vsn-040--erros__rep2 | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-040` | 200 |  | 0 | get-erros | catálogo VSN: código existente [repetição] |
| s846__get-erros__vsn-043--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-043` | 200 |  | 0 | get-erros | catálogo VSN: código existente |
| s849__get-erros__vsn-046--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-046` | 200 |  | 0 | get-erros | catálogo VSN: código existente |
| s851__get-erros__vsn-048--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-048` | 200 |  | 0 | get-erros | catálogo VSN: código existente |
| s854__get-erros__vsn-051--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-051` | 200 |  | 0 | get-erros | catálogo VSN: código existente |
| s857__get-erros__codigo-VSN_998--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-998` | 404 |  | 0 | get-erros | codigo: formato, caixa, espaços, outros prefixos e codificação [corpo vazio] |
| s860__get-erros__codigo-Vsn_001--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=Vsn-001` | 404 |  | 0 | get-erros | codigo: formato, caixa, espaços, outros prefixos e codificação [corpo vazio] |
| s862__get-erros__codigo-VSN_001_--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-001 ` | 404 |  | 0 | get-erros | codigo: formato, caixa, espaços, outros prefixos e codificação [corpo vazio] |
| s865__get-erros__codigo-REG_001--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=REG-001` | 404 |  | 0 | get-erros | codigo: formato, caixa, espaços, outros prefixos e codificação [corpo vazio] |
| s868__get-erros__codigo-x--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=x` | 404 |  | 0 | get-erros | codigo: formato, caixa, espaços, outros prefixos e codificação [corpo vazio] |
| s871__get-erros__codigo-VSN_001_--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-001;` | 404 |  | 0 | get-erros | codigo: formato, caixa, espaços, outros prefixos e codificação [corpo vazio] |
| s873__get-erros__codigo-VSN_2D001--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN%2D001` | 200 |  | 0 | get-erros | codigo: formato, caixa, espaços, outros prefixos e codificação |
| s876__get-erros__codigo-VSN_0__--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-0١١` | 404 |  | 0 | get-erros | codigo: formato, caixa, espaços, outros prefixos e codificação [corpo vazio] |
| s879__get-erros__codigo-repetido--erros | GET `/api/calculadora/observabilidade/simples-nacional/erros` `?codigo=VSN-001&codigo=VSN-002` | 404 |  | 0 | get-erros | codigo repetido: primeiro valor? [corpo vazio] |
| s882__get-atividades__data-2027_03_15--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2027-03-15` | 200 | 15 | 0 | get-atividades | data: obrigatória, formato e vigência (vazia antes de 2027-01-01) |
| s882__get-atividades__data-2027_03_15--atividades__rep2 | GET `/api/calculadora/simples-nacional/atividades` `?data=2027-03-15` | 200 | 15 | 0 | get-atividades | data: obrigatória, formato e vigência (vazia antes de 2027-01-01) [repetição] |
| s883__get-atividades__data-2027_01_01--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2027-01-01` | 200 | 15 | 0 | get-atividades | data: obrigatória, formato e vigência (vazia antes de 2027-01-01) |
| s884__get-atividades__data-2026_12_31--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2026-12-31` | 200 | 0 | 0 | get-atividades | data: obrigatória, formato e vigência (vazia antes de 2027-01-01) |
| s886__get-atividades__data-9999_12_31--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=9999-12-31` | 200 | 15 | 0 | get-atividades | data: obrigatória, formato e vigência (vazia antes de 2027-01-01) |
| s889__get-atividades__data-15_03_2027--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=15/03/2027` | 400 |  | 1 | get-atividades | data: obrigatória, formato e vigência (vazia antes de 2027-01-01) |
| s892__get-atividades__data-abc--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=abc` | 400 |  | 1 | get-atividades | data: obrigatória, formato e vigência (vazia antes de 2027-01-01) |
| s895__get-atividades__sem-data--atividades | GET `/api/calculadora/simples-nacional/atividades` | 400 |  | 1 | get-atividades | data ausente: 400 |
| s898__get-atividades__anexos-II--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2027-03-15&anexos=II` | 200 | 15 | 0 | get-atividades | anexos: filtro, derivação de disponível/anexosFaltantes/modoFatorR, 400 fora do domínio |
| s901__get-atividades__anexos-V--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2027-03-15&anexos=V` | 200 | 15 | 0 | get-atividades | anexos: filtro, derivação de disponível/anexosFaltantes/modoFatorR, 400 fora do domínio |
| s904__get-atividades__anexos-I_II_III_IV_V--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2027-03-15&anexos=I,II,III,IV,V` | 200 | 15 | 0 | get-atividades | anexos: filtro, derivação de disponível/anexosFaltantes/modoFatorR, 400 fora do domínio |
| s907__get-atividades__anexos-vazio--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2027-03-15&anexos=` | 200 | 15 | 0 | get-atividades | anexos: filtro, derivação de disponível/anexosFaltantes/modoFatorR, 400 fora do domínio |
| s909__get-atividades__anexos-i--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2027-03-15&anexos=i` | 400 |  | 1 | get-atividades | anexos: filtro, derivação de disponível/anexosFaltantes/modoFatorR, 400 fora do domínio |
| s912__get-atividades__anexos-_III--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2027-03-15&anexos= III` | 200 | 15 | 0 | get-atividades | anexos: filtro, derivação de disponível/anexosFaltantes/modoFatorR, 400 fora do domínio |
| s915__get-atividades__anexos-I_II--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2027-03-15&anexos=I;II` | 400 |  | 1 | get-atividades | anexos: filtro, derivação de disponível/anexosFaltantes/modoFatorR, 400 fora do domínio |
| s918__get-atividades__tpdoc-55--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2027-03-15&tpDoc=55` | 200 | 15 | 0 | get-atividades | tpDoc: admissivelNoDocumento, 400 não numérico/desconhecido |
| s921__get-atividades__tpdoc-67--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2027-03-15&tpDoc=67` | 200 | 15 | 0 | get-atividades | tpDoc: admissivelNoDocumento, 400 não numérico/desconhecido |
| s924__get-atividades__tpdoc-62--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2027-03-15&tpDoc=62` | 200 | 15 | 0 | get-atividades | tpDoc: admissivelNoDocumento, 400 não numérico/desconhecido |
| s927__get-atividades__tpdoc-999--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2027-03-15&tpDoc=999` | 400 |  | 1 | get-atividades | tpDoc: admissivelNoDocumento, 400 não numérico/desconhecido |
| s930__get-atividades__tpdoc-055--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2027-03-15&tpDoc=055` | 200 | 15 | 0 | get-atividades | tpDoc: admissivelNoDocumento, 400 não numérico/desconhecido |
| s933__get-atividades__tpdoc-1_5--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2027-03-15&tpDoc=1.5` | 400 |  | 1 | get-atividades | tpDoc: admissivelNoDocumento, 400 não numérico/desconhecido |
| s935__get-atividades__cclasstrib-000001--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2027-03-15&cClassTrib=000001` | 200 | 15 | 0 | get-atividades | cClassTrib: compativelComClassTrib (vedado em não tributável), 400 desconhecido |
| s938__get-atividades__cclasstrib-550001--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2027-03-15&cClassTrib=550001` | 200 | 15 | 0 | get-atividades | cClassTrib: compativelComClassTrib (vedado em não tributável), 400 desconhecido |
| s941__get-atividades__cclasstrib-999999--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2027-03-15&cClassTrib=999999` | 400 |  | 1 | get-atividades | cClassTrib: compativelComClassTrib (vedado em não tributável), 400 desconhecido |
| s944__get-atividades__cclasstrib-_000001--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2027-03-15&cClassTrib= 000001` | 200 | 15 | 0 | get-atividades | cClassTrib: compativelComClassTrib (vedado em não tributável), 400 desconhecido |
| s947__get-atividades__cclasstrib-820001--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2027-03-15&cClassTrib=820001` | 200 | 15 | 0 | get-atividades | cClassTrib: compativelComClassTrib (vedado em não tributável), 400 desconhecido |
| s950__get-atividades__combo-tpdoc-91-cclass-410001-anexos-III--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2027-03-15&tpDoc=91&cClassTrib=410001&anexos=III` | 200 | 15 | 0 | get-atividades | combinação de filtros e ordem de validação (anexos, tpDoc, cClassTrib) |
| s953__get-atividades__combo-tpdoc-abc-anexos-vi--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2027-03-15&tpDoc=abc&anexos=VI` | 400 |  | 1 | get-atividades | combinação de filtros e ordem de validação (anexos, tpDoc, cClassTrib) |
| s956__get-atividades__data-2026-com-filtros--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2026-12-31&tpDoc=55&anexos=III` | 200 | 0 | 0 | get-atividades | data pré-vigência com filtros: lista vazia |
| s957__get-atividades__data-2026-tpdoc-abc--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2026-12-31&tpDoc=abc` | 400 |  | 1 | get-atividades | data pré-vigência com tpDoc inválido |
| s958__get-atividades__data-2030-completa--atividades | GET `/api/calculadora/simples-nacional/atividades` `?data=2030-01-01` | 200 | 15 | 0 | get-atividades | lista em 2030 |
| s961__get-atividade-codigo__codigo-01--atividade-codigo | GET `/api/calculadora/simples-nacional/atividades/01` `?data=2027-03-15` | 200 |  | 0 | get-atividade-codigo | atividade por código (15 linhas do catálogo) |
| s963__get-atividade-codigo__codigo-03--atividade-codigo | GET `/api/calculadora/simples-nacional/atividades/03` `?data=2027-03-15` | 200 |  | 0 | get-atividade-codigo | atividade por código (15 linhas do catálogo) |
| s965__get-atividade-codigo__codigo-05--atividade-codigo | GET `/api/calculadora/simples-nacional/atividades/05` `?data=2027-03-15` | 200 |  | 0 | get-atividade-codigo | atividade por código (15 linhas do catálogo) |
| s967__get-atividade-codigo__codigo-07--atividade-codigo | GET `/api/calculadora/simples-nacional/atividades/07` `?data=2027-03-15` | 200 |  | 0 | get-atividade-codigo | atividade por código (15 linhas do catálogo) |
| s969__get-atividade-codigo__codigo-09--atividade-codigo | GET `/api/calculadora/simples-nacional/atividades/09` `?data=2027-03-15` | 200 |  | 0 | get-atividade-codigo | atividade por código (15 linhas do catálogo) |
| s969__get-atividade-codigo__codigo-09--atividade-codigo__rep2 | GET `/api/calculadora/simples-nacional/atividades/09` `?data=2027-03-15` | 200 |  | 0 | get-atividade-codigo | atividade por código (15 linhas do catálogo) [repetição] |
| s971__get-atividade-codigo__codigo-11--atividade-codigo | GET `/api/calculadora/simples-nacional/atividades/11` `?data=2027-03-15` | 200 |  | 0 | get-atividade-codigo | atividade por código (15 linhas do catálogo) |
| s973__get-atividade-codigo__codigo-13--atividade-codigo | GET `/api/calculadora/simples-nacional/atividades/13` `?data=2027-03-15` | 200 |  | 0 | get-atividade-codigo | atividade por código (15 linhas do catálogo) |
| s975__get-atividade-codigo__codigo-90--atividade-codigo | GET `/api/calculadora/simples-nacional/atividades/90` `?data=2027-03-15` | 200 |  | 0 | get-atividade-codigo | atividade por código (15 linhas do catálogo) |
| s978__get-atividade-codigo__inexistente-9--atividade-codigo | GET `/api/calculadora/simples-nacional/atividades/9` `?data=2027-03-15` | 404 |  | 0 | get-atividade-codigo | código inexistente/inválido: 404 de corpo vazio [corpo vazio] |
| s980__get-atividade-codigo__inexistente-15--atividade-codigo | GET `/api/calculadora/simples-nacional/atividades/15` `?data=2027-03-15` | 404 |  | 0 | get-atividade-codigo | código inexistente/inválido: 404 de corpo vazio [corpo vazio] |
| s982__get-atividade-codigo__inexistente-abc--atividade-codigo | GET `/api/calculadora/simples-nacional/atividades/abc` `?data=2027-03-15` | 404 |  | 0 | get-atividade-codigo | código inexistente/inválido: 404 de corpo vazio [corpo vazio] |
| s985__get-atividade-codigo__inexistente-009--atividade-codigo | GET `/api/calculadora/simples-nacional/atividades/009` `?data=2027-03-15` | 404 |  | 0 | get-atividade-codigo | código inexistente/inválido: 404 de corpo vazio [corpo vazio] |
| s987__get-atividade-codigo__inexistente-ab_2Fcd--atividade-codigo | GET `/api/calculadora/simples-nacional/atividades/ab%2Fcd` `?data=2027-03-15` | 400 |  | 0 | get-atividade-codigo | código inexistente/inválido: 404 de corpo vazio [corpo não JSON] |
| s989__get-atividade-codigo__inexistente-99--atividade-codigo | GET `/api/calculadora/simples-nacional/atividades/99` `?data=2027-03-15` | 404 |  | 0 | get-atividade-codigo | código inexistente/inválido: 404 de corpo vazio [corpo vazio] |
| s992__get-atividade-codigo__09-2026--atividade-codigo | GET `/api/calculadora/simples-nacional/atividades/09` `?data=2026-12-31` | 404 |  | 0 | get-atividade-codigo | data anterior à vigência: 404 [corpo vazio] |
| s993__get-atividade-codigo__09-anexos-III--atividade-codigo | GET `/api/calculadora/simples-nacional/atividades/09` `?data=2027-03-15&anexos=III` | 200 |  | 0 | get-atividade-codigo | anexos ignorado em /{codigo}: OPCIONAL |
| s995__get-atividade-codigo__90-cclass-000001--atividade-codigo | GET `/api/calculadora/simples-nacional/atividades/90` `?data=2027-03-15&cClassTrib=000001` | 200 |  | 0 | get-atividade-codigo | atividade 90 com cClassTrib tpRBSN 1: incompatível |
| s996__get-atividade-codigo__90-cclass-410001--atividade-codigo | GET `/api/calculadora/simples-nacional/atividades/90` `?data=2027-03-15&cClassTrib=410001` | 200 |  | 0 | get-atividade-codigo | atividade 90 com tpRBSN 0: compatível |
| s998__get-atividade-codigo__90-cclass-410008--atividade-codigo | GET `/api/calculadora/simples-nacional/atividades/90` `?data=2027-03-15&cClassTrib=410008` | 200 |  | 0 | get-atividade-codigo | atividade 90 com tpRBSN 2: incompatível |
