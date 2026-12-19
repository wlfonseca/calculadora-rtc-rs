# Corpus de paridade: cálculo do regime regular (ampliação)

Gerado por POST real contra o serviço Java em produção (`deploy-nfse-prod-a-1`, rede interna), uma chamada por vez, com pausa. Só POST de cálculo, sem efeitos colaterais.
Rotas com o context-path `/api`. `request.json` é o corpo byte a byte (mesmo para JSON inválido); `response.json` é o corpo exato da resposta (pode estar vazio); `meta.json` traz status, cabeçalhos (content-type, x-calc-*, x-warning-dados-simulados, cache-control), o grupo e o **ramo ou regra** que o caso mira.
Casos com `repete_de` repetem a mesma entrada de outro caso, para detectar não determinismo; `meta.json` registra `nao_deterministico` e `variacao_entre_repeticoes`. O `timestamp` dos ProblemDetail sempre varia (`variavel: ["timestamp"]`).
`itens` = tamanho de `objetos`; `erros` = soma dos `erros` por item mais `errors` do corpo, ou 1 para ProblemDetail sem lista; na NFS-e `itens` = 1 quando há `baseCalculo`.

Total: **588** casos.

## Distribuição

### Por rota

| rota | casos |
|---|---|
| `/api/calculadora/nfse/base-calculo` | 54 |
| `/api/calculadora/observabilidade/regime-geral` | 144 |
| `/api/calculadora/regime-geral` | 390 |

### Por status HTTP

| status | casos |
|---|---|
| 200 | 329 |
| 400 | 126 |
| 404 | 32 |
| 415 | 6 |
| 422 | 89 |
| 500 | 6 |

### Rota x status

| rota | status | casos |
|---|---|---|
| `/api/calculadora/nfse/base-calculo` | 200 | 23 |
| `/api/calculadora/nfse/base-calculo` | 400 | 26 |
| `/api/calculadora/nfse/base-calculo` | 415 | 1 |
| `/api/calculadora/nfse/base-calculo` | 500 | 4 |
| `/api/calculadora/observabilidade/regime-geral` | 200 | 110 |
| `/api/calculadora/observabilidade/regime-geral` | 400 | 14 |
| `/api/calculadora/observabilidade/regime-geral` | 415 | 1 |
| `/api/calculadora/observabilidade/regime-geral` | 422 | 18 |
| `/api/calculadora/observabilidade/regime-geral` | 500 | 1 |
| `/api/calculadora/regime-geral` | 200 | 196 |
| `/api/calculadora/regime-geral` | 400 | 86 |
| `/api/calculadora/regime-geral` | 404 | 32 |
| `/api/calculadora/regime-geral` | 415 | 4 |
| `/api/calculadora/regime-geral` | 422 | 71 |
| `/api/calculadora/regime-geral` | 500 | 1 |

### Por grupo

| grupo | casos |
|---|---|
| classificacao | 75 |
| componentes | 38 |
| compragov | 41 |
| datas | 34 |
| desoneracao | 18 |
| diferimento | 8 |
| is | 55 |
| itens | 44 |
| json | 34 |
| monofasia | 4 |
| nfse | 54 |
| nomenclatura | 34 |
| quantidade | 20 |
| reducao | 7 |
| suspensao | 4 |
| uf | 26 |
| validacao | 62 |
| valores | 30 |

### Não determinismo entre repetições

- c381__itens__dois-invalidos-erros-distintos--regime-geral (timestamp; conteúdo do corpo)
- c381__itens__dois-invalidos-erros-distintos--regime-geral__rep2 (timestamp; conteúdo do corpo)
- c383__itens__dois-invalidos-validacao--regime-geral (timestamp; ordem das violações em detail (mesmo conjunto))
- c383__itens__dois-invalidos-validacao--regime-geral__rep2 (timestamp; ordem das violações em detail (mesmo conjunto))
- c456__validacao__multiplas-violacoes-ordem--regime-geral (timestamp; ordem das violações em detail (mesmo conjunto))
- c456__validacao__multiplas-violacoes-ordem--regime-geral__rep2 (timestamp; ordem das violações em detail (mesmo conjunto))
- c458__validacao__multiplas-violacoes-aninhadas--regime-geral (timestamp; ordem das violações em detail (mesmo conjunto))
- c458__validacao__multiplas-violacoes-aninhadas--regime-geral__rep2 (timestamp; ordem das violações em detail (mesmo conjunto))
- c459__validacao__multiplas-violacoes-aninhadas--observabilidade-regime-geral (ordem das violações em detail (mesmo conjunto))
- c459__validacao__multiplas-violacoes-aninhadas--observabilidade-regime-geral__rep2 (ordem das violações em detail (mesmo conjunto))
- c460__validacao__multiplas-violacoes-compgov--regime-geral (timestamp; ordem das violações em detail (mesmo conjunto))
- c460__validacao__multiplas-violacoes-compgov--regime-geral__rep2 (timestamp; ordem das violações em detail (mesmo conjunto))
- c545__nfse__vazio--nfse-base-calculo (timestamp; ordem das violações em detail (mesmo conjunto))
- c545__nfse__vazio--nfse-base-calculo__rep2 (timestamp; ordem das violações em detail (mesmo conjunto))

## Casos

| nome | rota | status | itens | erros | grupo | ramo ou regra |
|---|---|---|---|---|---|---|
| c001__valores__base-zero--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c002__valores__base-um-centavo--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c003__valores__base-um-centavo--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c004__valores__base-meio-centavo--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c005__valores__base-muitas-casas--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c006__valores__base-muitas-casas--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c007__valores__base-333-33--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c007__valores__base-333-33--regime-geral__rep2 | `/api/calculadora/regime-geral` | 200 | 1 | 0 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo [repetição] |
| c008__valores__base-333-33--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c008__valores__base-333-33--observabilidade-regime-geral__rep2 | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo [repetição] |
| c009__valores__base-max-13-inteiros--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c010__valores__base-max-13-inteiros--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c011__valores__base-14-inteiros--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c012__valores__base-negativo-centavo--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c013__valores__base-negativo--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c014__valores__base-cientifica--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c015__valores__base-cientifica-pequena--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c016__valores__base-inteiro-grande--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c017__valores__base-string-letras--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c018__valores__base-nulo--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c019__valores__base-nulo--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c020__valores__base-booleano--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c021__valores__base-objeto--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c022__valores__base-arredonda-half-even-x5--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | valores | arredondamento HALF_EVEN de 8 casas e formatação em 2 |
| c023__valores__base-arredonda-baixo--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | valores | arredondamento HALF_EVEN de 8 casas e formatação em 2 |
| c024__valores__base-mil-e-um-centavo--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | valores | arredondamento HALF_EVEN de 8 casas e formatação em 2 |
| c025__valores__base-reducao-200044-001--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | valores | redução de alíquota (percentualReducao) com bases extremas |
| c026__valores__base-reducao-200044-33333--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | valores | redução de alíquota (percentualReducao) com bases extremas |
| c027__valores__base-reducao-200044-100000099--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | valores | redução de alíquota (percentualReducao) com bases extremas |
| c028__valores__base-reducao-200044-__RAW999999999999999__--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | valores | redução de alíquota (percentualReducao) com bases extremas |
| c029__quantidade__qtd-zero--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | quantidade | quantidade: default 1, @Digits(11,4), formatação de quantidade |
| c030__quantidade__qtd-frac--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | quantidade | quantidade: default 1, @Digits(11,4), formatação de quantidade |
| c031__quantidade__qtd-frac--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | quantidade | quantidade: default 1, @Digits(11,4), formatação de quantidade |
| c032__quantidade__qtd-milhar--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | quantidade | quantidade: default 1, @Digits(11,4), formatação de quantidade |
| c033__quantidade__qtd-max--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | quantidade | quantidade: default 1, @Digits(11,4), formatação de quantidade |
| c034__quantidade__qtd-12-inteiros--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | quantidade | quantidade: default 1, @Digits(11,4), formatação de quantidade |
| c035__quantidade__qtd-nulo--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | quantidade | quantidade: default 1, @Digits(11,4), formatação de quantidade |
| c036__quantidade__qtd-nulo--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | quantidade | quantidade: default 1, @Digits(11,4), formatação de quantidade |
| c037__quantidade__qtd-ausente--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | quantidade | quantidade: default 1, @Digits(11,4), formatação de quantidade |
| c038__quantidade__qtd-ausente--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | quantidade | quantidade: default 1, @Digits(11,4), formatação de quantidade |
| c039__quantidade__qtd-cientifica--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | quantidade | quantidade: default 1, @Digits(11,4), formatação de quantidade |
| c040__quantidade__qtd-inteira-grande--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | quantidade | quantidade: default 1, @Digits(11,4), formatação de quantidade |
| c041__quantidade__unidade-ausente--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | quantidade | unidade: default UN, tamanho, domínio |
| c042__quantidade__unidade-vazia--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | quantidade | unidade: default UN, tamanho, domínio |
| c043__quantidade__unidade-seis--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | quantidade | unidade: default UN, tamanho, domínio |
| c044__quantidade__unidade-sete--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | quantidade | unidade: default UN, tamanho, domínio |
| c045__quantidade__unidade-kg--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | quantidade | unidade: default UN, tamanho, domínio |
| c046__quantidade__unidade-m3--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | quantidade | unidade: default UN, tamanho, domínio |
| c047__quantidade__unidade-inexistente--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | quantidade | unidade: default UN, tamanho, domínio |
| c048__quantidade__unidade-numero--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | quantidade | unidade: default UN, tamanho, domínio |
| c049__datas__2025-12-31-com-nominais-correto--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | datas | data do fato gerador: vigência de classificação/alíquotas e REG-036/037 (ano 2027) |
| c050__datas__2025-12-31-com-nominais-correto--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | datas | data do fato gerador: vigência de classificação/alíquotas e REG-036/037 (ano 2027) |
| c051__datas__2025-12-31-nominais-invertido--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | datas | REG-036 alíquotas nominais antes de 2027 |
| c052__datas__2026-01-01-com-nominais-correto--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | datas | data do fato gerador: vigência de classificação/alíquotas e REG-036/037 (ano 2027) |
| c053__datas__2026-12-31-com-nominais-correto--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | datas | data do fato gerador: vigência de classificação/alíquotas e REG-036/037 (ano 2027) |
| c054__datas__2026-12-31-com-nominais-correto--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | datas | data do fato gerador: vigência de classificação/alíquotas e REG-036/037 (ano 2027) |
| c055__datas__2026-12-31-nominais-invertido--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | datas | REG-036 alíquotas nominais antes de 2027 |
| c056__datas__2026-12-31-utc-com-nominais-correto--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | datas | data do fato gerador: vigência de classificação/alíquotas e REG-036/037 (ano 2027) |
| c057__datas__2027-01-01-com-nominais-correto--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | datas | data do fato gerador: vigência de classificação/alíquotas e REG-036/037 (ano 2027) |
| c058__datas__2027-01-01-nominais-invertido--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | datas | REG-037 sem alíquotas nominais |
| c059__datas__2027-01-01-utc-com-nominais-correto--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | datas | data do fato gerador: vigência de classificação/alíquotas e REG-036/037 (ano 2027) |
| c060__datas__2028-12-31-com-nominais-correto--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | datas | data do fato gerador: vigência de classificação/alíquotas e REG-036/037 (ano 2027) |
| c061__datas__2030-06-01-com-nominais-correto--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | datas | data do fato gerador: vigência de classificação/alíquotas e REG-036/037 (ano 2027) |
| c062__datas__2032-12-31-com-nominais-correto--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | datas | data do fato gerador: vigência de classificação/alíquotas e REG-036/037 (ano 2027) |
| c063__datas__2033-12-31-com-nominais-correto--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | datas | data do fato gerador: vigência de classificação/alíquotas e REG-036/037 (ano 2027) |
| c064__datas__2033-12-31-com-nominais-correto--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | datas | data do fato gerador: vigência de classificação/alíquotas e REG-036/037 (ano 2027) |
| c065__datas__2033-12-31-nominais-invertido--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | datas | REG-037 sem alíquotas nominais |
| c066__datas__2034-01-01-com-nominais-correto--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | datas | data do fato gerador: vigência de classificação/alíquotas e REG-036/037 (ano 2027) |
| c067__datas__2034-01-01-nominais-invertido--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | datas | REG-037 sem alíquotas nominais |
| c068__datas__2099-01-01-com-nominais-correto--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | datas | data do fato gerador: vigência de classificação/alíquotas e REG-036/037 (ano 2027) |
| c069__datas__offset-mais14-com-nominais-correto--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | datas | data do fato gerador: vigência de classificação/alíquotas e REG-036/037 (ano 2027) |
| c070__datas__dataHoraEmissao-deprecada--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | datas | getFatoGeradorAplicavel: cai em dataHoraEmissao |
| c071__datas__dataHoraEmissao-deprecada--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | datas | getFatoGeradorAplicavel: cai em dataHoraEmissao |
| c072__datas__sem-data--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | datas | REG-021 data não informada |
| c073__datas__sem-data--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 422 |  | 1 | datas | REG-021 data não informada |
| c074__datas__invalida-somente-data--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 400 |  | 1 | datas | deserializador de OffsetDateTime (regex + parse) |
| c075__datas__invalida-formato-br--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | datas | deserializador de OffsetDateTime (regex + parse) |
| c076__datas__invalida-mes-13--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 400 |  | 1 | datas | deserializador de OffsetDateTime (regex + parse) |
| c077__datas__invalida-dia-31-fev--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | datas | deserializador de OffsetDateTime (regex + parse) |
| c078__datas__invalida-numero--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | datas | deserializador de OffsetDateTime (regex + parse) |
| c079__datas__invalida-nula--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | datas | deserializador de OffsetDateTime (regex + parse) |
| c080__datas__invalida-sem-offset--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | datas | deserializador de OffsetDateTime (regex + parse) |
| c081__datas__invalida-espaco--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | datas | deserializador de OffsetDateTime (regex + parse) |
| c082__datas__invalida-hora-25--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | datas | deserializador de OffsetDateTime (regex + parse) |
| c083__uf__AM-1300029--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | uf | UF e município válidos por unidade da federação (REG-018/019/020 no caminho feliz) |
| c084__uf__AM-1300029--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | uf | UF e município válidos por unidade da federação (REG-018/019/020 no caminho feliz) |
| c085__uf__CE-2300101--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | uf | UF e município válidos por unidade da federação (REG-018/019/020 no caminho feliz) |
| c086__uf__DF-5300108--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | uf | UF e município válidos por unidade da federação (REG-018/019/020 no caminho feliz) |
| c087__uf__GO-5200050--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | uf | UF e município válidos por unidade da federação (REG-018/019/020 no caminho feliz) |
| c088__uf__MG-3100104--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | uf | UF e município válidos por unidade da federação (REG-018/019/020 no caminho feliz) |
| c089__uf__PR-4100103--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | uf | UF e município válidos por unidade da federação (REG-018/019/020 no caminho feliz) |
| c090__uf__RJ-3300100--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | uf | UF e município válidos por unidade da federação (REG-018/019/020 no caminho feliz) |
| c091__uf__SC-4200051--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | uf | UF e município válidos por unidade da federação (REG-018/019/020 no caminho feliz) |
| c092__uf__SP-3550308--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | uf | UF e município válidos por unidade da federação (REG-018/019/020 no caminho feliz) |
| c093__uf__TO-1700251--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | uf | UF e município válidos por unidade da federação (REG-018/019/020 no caminho feliz) |
| c094__uf__sem-uf-deriva-do-municipio--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | uf | uf nula: UF derivada do município |
| c095__uf__sem-uf-deriva-do-municipio--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | uf | uf nula: UF derivada do município |
| c096__uf__uf-inexistente-ZZ--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | uf | REG-020 |
| c097__uf__uf-inexistente-ZZ--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 422 |  | 1 | uf | REG-020 |
| c098__uf__uf-tres-letras--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 422 |  | 1 | uf | @Size(2) em uf |
| c099__uf__uf-numero--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | uf | tipo errado em uf |
| c100__uf__municipio-de-outra-uf--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | uf | REG-018 |
| c101__uf__municipio-de-outra-uf--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 422 |  | 1 | uf | REG-018 |
| c102__uf__municipio-zero--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | uf | município 0 (limite @Min/@Max) |
| c103__uf__municipio-8-digitos--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | uf | @Max 9999999 |
| c104__uf__municipio-negativo--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | uf | @Min |
| c105__uf__municipio-string--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | uf | coerção de string para Long |
| c106__uf__municipio-nulo--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | uf | @NotNull municipio |
| c107__uf__municipio-nulo--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 422 |  | 1 | uf | @NotNull municipio |
| c108__uf__municipio-sem-uf-inexistente--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | uf | uf nula e município inexistente |
| c109__classificacao__2026-000-000001--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 3, tipo de alíquota Padrão, CST 000 |
| c109__classificacao__2026-000-000001--observabilidade-regime-geral__rep2 | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 3, tipo de alíquota Padrão, CST 000 [repetição] |
| c110__classificacao__2026-000-000003--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 3, tipo de alíquota Padrão, CST 000 |
| c111__classificacao__2026-010-010001--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 4, tipo de alíquota Uniforme setorial, CST 010 |
| c112__classificacao__2026-010-010002--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 5, tipo de alíquota Uniforme setorial, CST 010 |
| c113__classificacao__2026-011-011001--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 6, tipo de alíquota Uniforme nacional (referência), CST 011 |
| c114__classificacao__2026-011-011005--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 8, tipo de alíquota Uniforme nacional (referência), CST 011 |
| c115__classificacao__2026-200-200001--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 9, tipo de alíquota Padrão, CST 200 |
| c116__classificacao__2026-200-200016--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 9, tipo de alíquota Padrão, CST 200 |
| c117__classificacao__2026-200-200024--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 39, tipo de alíquota Padrão, CST 200 |
| c118__classificacao__2026-200-200026--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 11, tipo de alíquota Padrão, CST 200 |
| c119__classificacao__2026-200-200027--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 12, tipo de alíquota Padrão, CST 200 |
| c120__classificacao__2026-200-200035--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 13, tipo de alíquota Padrão, CST 200 |
| c121__classificacao__2026-200-200047--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 15, tipo de alíquota Padrão, CST 200 |
| c122__classificacao__2026-200-200052--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 16, tipo de alíquota Padrão, CST 200 |
| c123__classificacao__2026-220-220001--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | classificacao | varredura CST/cClassTrib em 2026: tratamento 34, tipo de alíquota Fixa, CST 220 |
| c124__classificacao__2026-220-220002--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | classificacao | varredura CST/cClassTrib em 2026: tratamento 35, tipo de alíquota Fixa, CST 220 |
| c125__classificacao__2026-221-221001--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 43, tipo de alíquota Fixa, CST 221 |
| c126__classificacao__2026-221-221001--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 43, tipo de alíquota Fixa, CST 221 |
| c127__classificacao__2026-222-222001--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 17, tipo de alíquota Padrão, CST 222 |
| c128__classificacao__2026-400-400001--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 18, tipo de alíquota Sem alíquota, CST 400 |
| c129__classificacao__2026-410-410001--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 19, tipo de alíquota Sem alíquota, CST 410 |
| c130__classificacao__2026-410-410019--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 40, tipo de alíquota Sem alíquota, CST 410 |
| c131__classificacao__2026-410-410999--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 19, tipo de alíquota Sem alíquota, CST 410 |
| c132__classificacao__2026-510-510001--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 20, tipo de alíquota Padrão, CST 510 |
| c133__classificacao__2026-515-515001--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 21, tipo de alíquota Padrão, CST 515 |
| c134__classificacao__2026-550-550001--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 22, tipo de alíquota Sem alíquota, CST 550 |
| c135__classificacao__2026-550-550016--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 22, tipo de alíquota Sem alíquota, CST 550 |
| c136__classificacao__2026-550-550025--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 22, tipo de alíquota Sem alíquota, CST 550 |
| c137__classificacao__2026-620-620001--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | classificacao | varredura CST/cClassTrib em 2026: tratamento 23, tipo de alíquota Uniforme setorial, CST 620 |
| c138__classificacao__2026-620-620002--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | classificacao | varredura CST/cClassTrib em 2026: tratamento 24, tipo de alíquota Uniforme setorial, CST 620 |
| c139__classificacao__2026-620-620004--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | classificacao | varredura CST/cClassTrib em 2026: tratamento 26, tipo de alíquota Uniforme setorial, CST 620 |
| c140__classificacao__2026-620-620005--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | classificacao | varredura CST/cClassTrib em 2026: tratamento 27, tipo de alíquota Uniforme setorial, CST 620 |
| c141__classificacao__2026-620-620007--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | classificacao | varredura CST/cClassTrib em 2026: tratamento 42, tipo de alíquota Sem alíquota, CST 620 |
| c142__classificacao__2026-800-800001--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | classificacao | varredura CST/cClassTrib em 2026: tratamento 29, tipo de alíquota Sem alíquota, CST 800 |
| c143__classificacao__2026-810-810001--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | classificacao | varredura CST/cClassTrib em 2026: tratamento 30, tipo de alíquota Sem alíquota, CST 810 |
| c144__classificacao__2026-810-810001--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | classificacao | varredura CST/cClassTrib em 2026: tratamento 30, tipo de alíquota Sem alíquota, CST 810 |
| c145__classificacao__2026-811-811001--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | classificacao | varredura CST/cClassTrib em 2026: tratamento 31, tipo de alíquota Sem alíquota, CST 811 |
| c146__classificacao__2026-820-820001--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 32, tipo de alíquota Sem alíquota, CST 820 |
| c147__classificacao__2026-820-820001--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 32, tipo de alíquota Sem alíquota, CST 820 |
| c148__classificacao__2026-830-830001--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | classificacao | varredura CST/cClassTrib em 2026: tratamento 33, tipo de alíquota Sem alíquota, CST 830 |
| c149__classificacao__vigencia-fim-220001-em-2026-01-01--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | classificacao | vigência da classificação que termina em 2026-01-01 e warning 5 (CST 220) |
| c150__classificacao__vigencia-fim-220003-em-2026-01-01--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | classificacao | vigência da classificação que termina em 2026-01-01 e warning 5 (CST 220) |
| c151__classificacao__2027-010-010001--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | classificacao | 2027 com alíquotas nominais: tratamento 4, tipo Uniforme setorial, CST 010 |
| c152__classificacao__2027-011-011001--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | classificacao | 2027 com alíquotas nominais: tratamento 6, tipo Uniforme nacional (referência), CST 011 |
| c153__classificacao__2027-011-011005--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | classificacao | 2027 com alíquotas nominais: tratamento 8, tipo Uniforme nacional (referência), CST 011 |
| c154__classificacao__2027-200-200001--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | classificacao | 2027 com alíquotas nominais: tratamento 9, tipo Padrão, CST 200 |
| c155__classificacao__2027-200-200027--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | classificacao | 2027 com alíquotas nominais: tratamento 12, tipo Padrão, CST 200 |
| c156__classificacao__2027-200-200028--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | classificacao | 2027 com alíquotas nominais: tratamento 13, tipo Padrão, CST 200 |
| c157__classificacao__2027-200-200052--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | classificacao | 2027 com alíquotas nominais: tratamento 16, tipo Padrão, CST 200 |
| c158__classificacao__2027-200-200052--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | classificacao | 2027 com alíquotas nominais: tratamento 16, tipo Padrão, CST 200 |
| c159__classificacao__2027-400-400001--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | classificacao | 2027 com alíquotas nominais: tratamento 18, tipo Sem alíquota, CST 400 |
| c160__classificacao__2027-510-510001--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | classificacao | 2027 com alíquotas nominais: tratamento 20, tipo Padrão, CST 510 |
| c161__classificacao__2027-515-515001--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | classificacao | 2027 com alíquotas nominais: tratamento 21, tipo Padrão, CST 515 |
| c162__classificacao__2027-620-620001--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | classificacao | 2027 com alíquotas nominais: tratamento 23, tipo Uniforme setorial, CST 620 |
| c163__classificacao__2027-620-620002--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | classificacao | 2027 com alíquotas nominais: tratamento 24, tipo Uniforme setorial, CST 620 |
| c164__classificacao__2027-620-620006--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | classificacao | 2027 com alíquotas nominais: tratamento 28, tipo Uniforme setorial, CST 620 |
| c165__classificacao__2027-620-620006--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | classificacao | 2027 com alíquotas nominais: tratamento 28, tipo Uniforme setorial, CST 620 |
| c166__classificacao__2027-810-810001--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | classificacao | 2027 com alíquotas nominais: tratamento 30, tipo Sem alíquota, CST 810 |
| c167__classificacao__2027-820-820001--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | classificacao | 2027 com alíquotas nominais: tratamento 32, tipo Sem alíquota, CST 820 |
| c168__classificacao__2027-830-830001--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | classificacao | 2027 com alíquotas nominais: tratamento 33, tipo Sem alíquota, CST 830 |
| c169__classificacao__2027-220-220003--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | classificacao | 2027 com alíquotas nominais: tratamento 36, tipo Fixa, CST 220 |
| c170__classificacao__2027-200-200022--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | classificacao | 2027 com alíquotas nominais: tratamento 38, tipo Padrão, CST 200 |
| c171__classificacao__2027-410-410019--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | classificacao | 2027 com alíquotas nominais: tratamento 40, tipo Sem alíquota, CST 410 |
| c172__classificacao__2027-620-620007--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | classificacao | 2027 com alíquotas nominais: tratamento 42, tipo Sem alíquota, CST 620 |
| c173__classificacao__so-IS-ou-inexistente-100-100001--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | classificacao | REG-005 classificação inexistente para o CBS/IBS na data |
| c174__classificacao__so-IS-ou-inexistente-300-300001--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | classificacao | REG-005 classificação inexistente para o CBS/IBS na data |
| c175__classificacao__so-IS-ou-inexistente-500-500001--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | classificacao | REG-005 classificação inexistente para o CBS/IBS na data |
| c176__classificacao__so-IS-ou-inexistente-999-999999--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | classificacao | REG-005 classificação inexistente para o CBS/IBS na data |
| c177__classificacao__so-IS-ou-inexistente-000-000000--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | classificacao | REG-005 classificação inexistente para o CBS/IBS na data |
| c178__classificacao__vinculo-200-000001--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | classificacao | REG-006 vínculo CST x cClassTrib (só checado com NCM/NBS) |
| c179__classificacao__vinculo-000-200044--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | classificacao | REG-006 vínculo CST x cClassTrib (só checado com NCM/NBS) |
| c180__classificacao__vinculo-550-200044--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | classificacao | REG-006 vínculo CST x cClassTrib (só checado com NCM/NBS) |
| c181__classificacao__cst-inexistente-777--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | classificacao | REG-004 situação tributária inexistente |
| c182__classificacao__cst-inexistente-777--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | classificacao | REG-004 situação tributária inexistente |
| c183__componentes__vFrete-isolado-2026-nfe--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | componentes | ElementoBaseCalculo vFrete: composição da base (tpDoc 55, 2026, bem) |
| c184__componentes__vSeg-isolado-2026-nfe--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | componentes | ElementoBaseCalculo vSeg: composição da base (tpDoc 55, 2026, bem) |
| c185__componentes__vOutro-isolado-2026-nfe--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | componentes | ElementoBaseCalculo vOutro: composição da base (tpDoc 55, 2026, bem) |
| c186__componentes__vII-isolado-2026-nfe--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | componentes | ElementoBaseCalculo vII: composição da base (tpDoc 55, 2026, bem) |
| c187__componentes__vIS-isolado-2026-nfe--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | componentes | ElementoBaseCalculo vIS: composição da base (tpDoc 55, 2026, bem) |
| c188__componentes__vDesc-isolado-2026-nfe--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | componentes | ElementoBaseCalculo vDesc: composição da base (tpDoc 55, 2026, bem) |
| c189__componentes__vPIS-isolado-2026-nfe--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | componentes | ElementoBaseCalculo vPIS: composição da base (tpDoc 55, 2026, bem) |
| c190__componentes__vCOFINS-isolado-2026-nfe--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | componentes | ElementoBaseCalculo vCOFINS: composição da base (tpDoc 55, 2026, bem) |
| c191__componentes__vICMS-isolado-2026-nfe--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | componentes | ElementoBaseCalculo vICMS: composição da base (tpDoc 55, 2026, bem) |
| c192__componentes__vICMS-isolado-2026-nfe--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | componentes | ElementoBaseCalculo vICMS: composição da base (tpDoc 55, 2026, bem) |
| c193__componentes__vFCP-isolado-2026-nfe--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | componentes | ElementoBaseCalculo vFCP: composição da base (tpDoc 55, 2026, bem) |
| c194__componentes__vFCPUFDest-isolado-2026-nfe--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | componentes | ElementoBaseCalculo vFCPUFDest: composição da base (tpDoc 55, 2026, bem) |
| c195__componentes__vICMSMono-isolado-2026-nfe--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | componentes | ElementoBaseCalculo vICMSMono: composição da base (tpDoc 55, 2026, bem) |
| c196__componentes__vISSQN-isolado-2026-nfe--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | componentes | ElementoBaseCalculo vISSQN: composição da base (tpDoc 55, 2026, bem) |
| c197__componentes__vII-nfce--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | componentes | vII em NFC-e (tpDoc 65): componente que só vale para NF-e ou bem |
| c198__componentes__vICMSUFDest-nfce--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | componentes | vICMSUFDest em NFC-e (tpDoc 65): componente que só vale para NF-e ou bem |
| c199__componentes__vFCPUFDest-nfce--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | componentes | vFCPUFDest em NFC-e (tpDoc 65): componente que só vale para NF-e ou bem |
| c200__componentes__servico-nbs-vISSQN--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | componentes | natureza SERVIÇO (nbs): vISSQN subtrai, vICMS não |
| c201__componentes__sem-natureza-sem-ncm-nbs--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | componentes | natureza nula não compõe elementos com natureza |
| c202__componentes__todos-os-componentes--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | componentes | soma e subtração de todos |
| c203__componentes__vis-2027--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | componentes | vIS compõe a partir de 2027 |
| c204__componentes__pis-cofins-2027-nao-compoe--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | componentes | vPIS/vCOFINS só até 2026 |
| c205__componentes__icms-2033-nao-compoe--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | componentes | vICMS só até 2032 |
| c206__componentes__sem-tpdoc--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | componentes | REG-024 tpDoc nulo com componentes |
| c207__componentes__tpdoc-57--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | componentes | REG-024 tpDoc diferente de 55/65 com componentes |
| c208__componentes__tpdoc-91--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | componentes | REG-024 tpDoc diferente de 55/65 com componentes |
| c209__componentes__tpdoc-1--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | componentes | REG-024 tpDoc diferente de 55/65 com componentes |
| c210__componentes__declarada-igual--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | componentes | baseCalculo declarada igual à calculada |
| c211__componentes__declarada-diverge--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | componentes | REG-034 base declarada diverge |
| c212__componentes__declarada-diverge--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | componentes | REG-034 base declarada diverge |
| c213__componentes__negativa-calculada--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | componentes | REG-023 base calculada negativa |
| c214__componentes__objeto-vazio-legado--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | componentes | gComponentesBC vazio cai no caminho legado |
| c215__componentes__objeto-vazio-sem-base--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | componentes | gComponentesBC vazio sem baseCalculo: REG-025 |
| c216__componentes__valor-negativo--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | componentes | @PositiveOrZero em componente |
| c217__componentes__muitas-casas--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | componentes | arredondamento da soma dos componentes em 8 casas |
| c218__componentes__nulos--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | componentes | componentes nulos são ignorados |
| c219__componentes__com-is--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | componentes | componentes com grupo impostoSeletivo (baseIS) |
| c220__componentes__com-is-base-diverge--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | componentes | REG-034 base do IS declarada diverge |
| c221__is__com-calculo-padrao--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | is | IS tratamento 1: ad valorem + ad rem |
| c222__is__sem-aliquota-informada-ncm-sem-lei--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | is | REG-035 incidência sem alíquota definida em lei |
| c223__is__sem-grupo-is-ncm-com-incidencia--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | is | REG-013 incidência sem grupo impostoSeletivo |
| c224__is__is-2026-nominais--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | is | REG-036 alíquota nominal de IS antes de 2027 |
| c225__is__is-2026-sem-nominais--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | IS informado em 2026 sem incidência (ignorado) |
| c226__is__aliq-so-ad-valorem--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | validação e cálculo das alíquotas nominais do IS |
| c227__is__aliq-so-ad-valorem--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | is | validação e cálculo das alíquotas nominais do IS |
| c228__is__aliq-so-ad-rem--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | is | validação e cálculo das alíquotas nominais do IS |
| c229__is__aliq-zeros--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | validação e cálculo das alíquotas nominais do IS |
| c230__is__aliq-acima-de-cem--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | is | validação e cálculo das alíquotas nominais do IS |
| c231__is__aliq-acima-de-cem--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | is | validação e cálculo das alíquotas nominais do IS |
| c232__is__aliq-quatro-casas--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | validação e cálculo das alíquotas nominais do IS |
| c233__is__aliq-adrem-grande--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | validação e cálculo das alíquotas nominais do IS |
| c234__is__aliq-adrem-negativo--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | is | validação e cálculo das alíquotas nominais do IS |
| c235__is__adrem-sem-unidade--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | is | REG-023 adRem informado sem unidade |
| c236__is__unidade-diferente-da-base--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | unidade do IS diferente da do banco |
| c237__is__quantidade-is-10--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | quantidade do IS (não a do item) entra no ad rem |
| c238__is__quantidade-is-10--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | is | quantidade do IS (não a do item) entra no ad rem |
| c239__is__quantidade-is-__RAW00001__--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | quantidade do IS (não a do item) entra no ad rem |
| c240__is__quantidade-is-null--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | is | quantidade do IS (não a do item) entra no ad rem |
| c241__is__quantidade-is-1--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | is | quantidade do IS (não a do item) entra no ad rem |
| c242__is__base-ii-10-base-consistente--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | validarBaseCalculoLegado: REG-023/025/026/027 e derivação da base |
| c243__is__base-ii-10-base-ausente--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | is | validarBaseCalculoLegado: REG-023/025/026/027 e derivação da base |
| c244__is__base-ii-10-base-inconsistente--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | is | validarBaseCalculoLegado: REG-023/025/026/027 e derivação da base |
| c245__is__base-ii-ausente-base-ausente--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | validarBaseCalculoLegado: REG-023/025/026/027 e derivação da base |
| c246__is__base-ii-ausente-base-menor--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | is | validarBaseCalculoLegado: REG-023/025/026/027 e derivação da base |
| c247__is__base-ii-ausente-base-maior--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | validarBaseCalculoLegado: REG-023/025/026/027 e derivação da base |
| c248__is__base-bcis-ausente--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | is | validarBaseCalculoLegado: REG-023/025/026/027 e derivação da base |
| c249__is__base-bcis-zero--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | validarBaseCalculoLegado: REG-023/025/026/027 e derivação da base |
| c250__is__cst-000-000001--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | CST/classificação do próprio grupo IS (tributo 1, tratamento 1) |
| c251__is__cst-000-000002--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | CST/classificação do próprio grupo IS (tributo 1, tratamento 1) |
| c252__is__cst-200-200001--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | CST/classificação do próprio grupo IS (tributo 1, tratamento 2) |
| c253__is__cst-200-200001--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | is | CST/classificação do próprio grupo IS (tributo 1, tratamento 2) |
| c254__is__cst-100-100001--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | CST/classificação do próprio grupo IS (tributo 1, tratamento 2) |
| c255__is__cst-300-300001--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | CST/classificação do próprio grupo IS (tributo 1, tratamento 2) |
| c256__is__cst-400-400001--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | CST/classificação do próprio grupo IS (tributo 1, tratamento 2) |
| c257__is__cst-600-600001--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | CST/classificação do próprio grupo IS (tributo 1, tratamento 2) |
| c258__is__cst-000-999999--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | is | CST/classificação do próprio grupo IS (tributo 1, tratamento inexistente) |
| c259__is__cst-999-000001--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | is | CST/classificação do próprio grupo IS (tributo 1, tratamento inexistente) |
| c260__is__cst-410-410001--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | is | CST/classificação do próprio grupo IS (tributo 1, tratamento inexistente) |
| c261__is__ncm-bebida-22030000--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | incidência do IS por NCM/NBS (prefixo mais longo, exceções) |
| c262__is__ncm-veiculo-87032100--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | incidência do IS por NCM/NBS (prefixo mais longo, exceções) |
| c263__is__ncm-mineral-26011100--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | incidência do IS por NCM/NBS (prefixo mais longo, exceções) |
| c264__is__ncm-ncm-sem-incidencia--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | incidência do IS por NCM/NBS (prefixo mais longo, exceções) |
| c265__is__ncm-servico-nbs--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | incidência do IS por NCM/NBS (prefixo mais longo, exceções) |
| c266__is__tpdoc-55--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | REG-032 IS fora de NF-e/NFC-e |
| c267__is__tpdoc-65--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | REG-032 IS fora de NF-e/NFC-e |
| c268__is__tpdoc-91--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | is | REG-032 IS fora de NF-e/NFC-e |
| c269__is__tpdoc-62--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | is | REG-032 IS fora de NF-e/NFC-e |
| c270__is__grupo-sem-cst--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | is | IS sem cst (validação) |
| c271__is__grupo-sem-base--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | is | IS sem baseCalculo (validação) |
| c272__is__grupo-cclass-curto--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | is | IS com cClassTrib de 5 dígitos |
| c273__is__grupo-nulo--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | is | impostoSeletivo: null |
| c274__is__is-multiplos-itens--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 2 | 0 | is | dois itens, um com IS e um sem |
| c275__is__total-is-2-itens--regime-geral | `/api/calculadora/regime-geral` | 200 | 2 | 0 | is | ISTot soma de dois itens com IS |
| c276__compragov__ente1-2029--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra governamental ente 1: pTransferenciaCBS em 2029, efetiva x bruta |
| c277__compragov__ente1-2029--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | compragov | compra governamental ente 1: pTransferenciaCBS em 2029, efetiva x bruta |
| c278__compragov__ente1-2027--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra governamental ente 1: pTransferenciaCBS em 2027, efetiva x bruta |
| c279__compragov__ente2-2026--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra governamental ente 2: pTransferenciaCBS em 2026, efetiva x bruta |
| c280__compragov__ente2-2029--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | compragov | compra governamental ente 2: pTransferenciaCBS em 2029, efetiva x bruta |
| c280__compragov__ente2-2029--observabilidade-regime-geral__rep2 | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | compragov | compra governamental ente 2: pTransferenciaCBS em 2029, efetiva x bruta [repetição] |
| c281__compragov__ente2-2033--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra governamental ente 2: pTransferenciaCBS em 2033, efetiva x bruta |
| c282__compragov__ente3-2026--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra governamental ente 3: pTransferenciaCBS em 2026, efetiva x bruta |
| c283__compragov__ente3-2029--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra governamental ente 3: pTransferenciaCBS em 2029, efetiva x bruta |
| c284__compragov__ente3-2033--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra governamental ente 3: pTransferenciaCBS em 2033, efetiva x bruta |
| c285__compragov__ente4-2026--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra governamental ente 4: pTransferenciaCBS em 2026, efetiva x bruta |
| c286__compragov__ente4-2029--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra governamental ente 4: pTransferenciaCBS em 2029, efetiva x bruta |
| c287__compragov__ente4-2033--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra governamental ente 4: pTransferenciaCBS em 2033, efetiva x bruta |
| c288__compragov__ente4-2027--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra governamental ente 4: pTransferenciaCBS em 2027, efetiva x bruta |
| c289__compragov__ente5-2029--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra governamental ente 5: pTransferenciaCBS em 2029, efetiva x bruta |
| c290__compragov__ente5-2033--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra governamental ente 5: pTransferenciaCBS em 2033, efetiva x bruta |
| c291__compragov__ente6-2029--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra governamental ente 6: pTransferenciaCBS em 2029, efetiva x bruta |
| c292__compragov__ente6-2033--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra governamental ente 6: pTransferenciaCBS em 2033, efetiva x bruta |
| c293__compragov__tpoper-2--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | tpOperGov 1..5 e fora do domínio |
| c294__compragov__tpoper-3--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | tpOperGov 1..5 e fora do domínio |
| c295__compragov__tpoper-4--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | tpOperGov 1..5 e fora do domínio |
| c296__compragov__tpoper-0--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | compragov | tpOperGov 1..5 e fora do domínio |
| c297__compragov__tpoper-6--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | compragov | tpOperGov 1..5 e fora do domínio |
| c298__compragov__invalido-ente-0--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | compragov | enum TipoEnteGovernamental / @NotNull |
| c299__compragov__invalido-ente-7--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | compragov | enum TipoEnteGovernamental / @NotNull |
| c300__compragov__invalido-ente-texto--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | compragov | enum TipoEnteGovernamental / @NotNull |
| c301__compragov__invalido-ente-nulo--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | compragov | enum TipoEnteGovernamental / @NotNull |
| c302__compragov__invalido-sem-ente--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 422 |  | 1 | compragov | enum TipoEnteGovernamental / @NotNull |
| c303__compragov__invalido-ente-string-num--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | enum TipoEnteGovernamental / @NotNull |
| c304__compragov__invalido-objeto-vazio--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | compragov | enum TipoEnteGovernamental / @NotNull |
| c305__compragov__invalido-nulo--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | enum TipoEnteGovernamental / @NotNull |
| c306__compragov__ente1-base-0--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra governamental com bases extremas (soma sem reescalar) |
| c307__compragov__ente1-base-__RAW100000099__--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra governamental com bases extremas (soma sem reescalar) |
| c308__compragov__ente2-base-0--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra governamental com bases extremas (soma sem reescalar) |
| c309__compragov__ente2-base-__RAW100000099__--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra governamental com bases extremas (soma sem reescalar) |
| c310__compragov__ente4-base-0--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra governamental com bases extremas (soma sem reescalar) |
| c311__compragov__ente4-base-__RAW100000099__--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra governamental com bases extremas (soma sem reescalar) |
| c312__compragov__com-reducao-cst200--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra gov + alíquota reduzida (gRed / pRedutor) |
| c313__compragov__cst410-sem-grupo--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | compragov | compra gov em CST sem grupo IBS/CBS |
| c314__compragov__dois-itens--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | compragov | compra gov com 2 itens (totais) |
| c315__compragov__dois-itens--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 2 | 2 | compragov | compra gov com 2 itens (totais) |
| c316__desoneracao__550001-reg-000--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | desoneracao | exige grupo de desoneração: REG-009/010/012 e troca de CST/cClassTrib |
| c317__desoneracao__550001-reg-200--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | desoneracao | exige grupo de desoneração: REG-009/010/012 e troca de CST/cClassTrib |
| c318__desoneracao__550001-reg-550--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | desoneracao | exige grupo de desoneração: REG-009/010/012 e troca de CST/cClassTrib |
| c319__desoneracao__550001-reg-550--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | desoneracao | exige grupo de desoneração: REG-009/010/012 e troca de CST/cClassTrib |
| c320__desoneracao__550001-reg-sem-cst--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | desoneracao | exige grupo de desoneração: REG-009/010/012 e troca de CST/cClassTrib |
| c321__desoneracao__550001-reg-sem-cst--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | desoneracao | exige grupo de desoneração: REG-009/010/012 e troca de CST/cClassTrib |
| c322__desoneracao__550001-reg-410--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | desoneracao | exige grupo de desoneração: REG-009/010/012 e troca de CST/cClassTrib |
| c323__desoneracao__550001-reg-200044--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | desoneracao | exige grupo de desoneração: REG-009/010/012 e troca de CST/cClassTrib |
| c324__desoneracao__550001-reg-nulo--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | desoneracao | exige grupo de desoneração: REG-009/010/012 e troca de CST/cClassTrib |
| c325__desoneracao__550002-reg-000--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | desoneracao | tratamento com exige-desoneração (550002) |
| c326__desoneracao__550016-reg-000--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | desoneracao | tratamento com exige-desoneração (550016) |
| c327__desoneracao__550023-reg-000--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | desoneracao | tratamento com exige-desoneração (550023) |
| c328__desoneracao__200022-reg-000--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | desoneracao | tratamento com exige-desoneração (200022) |
| c329__desoneracao__550001-2027--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | desoneracao | suspensão em 2027 com nominais |
| c330__desoneracao__550001-2027--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | desoneracao | suspensão em 2027 com nominais |
| c331__desoneracao__regular-informada-sem-exigir--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | desoneracao | REG-022 (código morto): tributacaoRegular informada sem ser exigida |
| c332__desoneracao__regular-informada-com-tpdoc--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | desoneracao | tributacaoRegular informada com tpDoc: valida vínculo com o tipo de DFe |
| c333__desoneracao__regular-com-compra-gov--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | desoneracao | tributacaoRegular + compra governamental 2029 |
| c334__diferimento__510001-base-0--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | diferimento | diferimento: vDif subtraído duas vezes e piso 0 (CST 510) |
| c335__diferimento__510001-base-001--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | diferimento | diferimento: vDif subtraído duas vezes e piso 0 (CST 510) |
| c336__diferimento__510001-base-33333--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | diferimento | diferimento: vDif subtraído duas vezes e piso 0 (CST 510) |
| c337__diferimento__510001-base-33333--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | diferimento | diferimento: vDif subtraído duas vezes e piso 0 (CST 510) |
| c338__diferimento__510001-base-100000099--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | diferimento | diferimento: vDif subtraído duas vezes e piso 0 (CST 510) |
| c339__diferimento__515001-2026--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | diferimento | diferimento com redução (CST 515) |
| c340__diferimento__510001-2027--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | diferimento | diferimento em 2027 com nominais |
| c341__diferimento__510001-compra-gov--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | diferimento | diferimento com compra governamental |
| c342__reducao__222001-metade-0--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | reducao | redução de base baseCalculoInformada*0.5 (tratamento 17) |
| c343__reducao__222001-metade-33333--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | reducao | redução de base baseCalculoInformada*0.5 (tratamento 17) |
| c344__reducao__222001-metade-100000099--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | reducao | redução de base baseCalculoInformada*0.5 (tratamento 17) |
| c345__reducao__nbs-200044--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | reducao | alíquota reduzida por NBS |
| c346__reducao__nbs-200038--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | reducao | alíquota reduzida por NBS |
| c347__reducao__410019-base-zero--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | reducao | base multiplicada por (1-100/100): item sem grupo IBS/CBS |
| c348__reducao__410019-base-zero--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | reducao | base multiplicada por (1-100/100): item sem grupo IBS/CBS |
| c349__monofasia__620001-uniforme-setorial--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | monofasia | CAL-007 ajuste incondicional em monofasia |
| c350__monofasia__620001-uniforme-setorial--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | monofasia | CAL-007 ajuste incondicional em monofasia |
| c351__monofasia__620001-2027--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | monofasia | monofasia em 2027 com nominais |
| c352__monofasia__620007-zera-tudo--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | monofasia | tratamento 42 zera alíquota, base e tributo |
| c353__suspensao__2026-warning-5-cst010--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | suspensao | warning 5: CST 010 em 2026 |
| c354__suspensao__2026-warning-5-cst010--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | suspensao | warning 5: CST 010 em 2026 |
| c355__suspensao__2025-cst221-sem-warning--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | suspensao | CST 221 em 2025 (antes de 2026): sem warning 5 |
| c356__suspensao__cst220-2027-warning-6--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | suspensao | warning 6 prevalece sobre 5 em 2027 |
| c357__itens__2-itens-iguais--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 2 | 0 | itens | totais e ordenação de muitos itens (parallelStream + sorted) |
| c358__itens__3-itens-iguais--regime-geral | `/api/calculadora/regime-geral` | 200 | 3 | 0 | itens | totais e ordenação de muitos itens (parallelStream + sorted) |
| c359__itens__3-itens-iguais--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 3 | 0 | itens | totais e ordenação de muitos itens (parallelStream + sorted) |
| c360__itens__5-itens-iguais--regime-geral | `/api/calculadora/regime-geral` | 200 | 5 | 0 | itens | totais e ordenação de muitos itens (parallelStream + sorted) |
| c360__itens__5-itens-iguais--regime-geral__rep2 | `/api/calculadora/regime-geral` | 200 | 5 | 0 | itens | totais e ordenação de muitos itens (parallelStream + sorted) [repetição] |
| c361__itens__5-itens-iguais--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 5 | 0 | itens | totais e ordenação de muitos itens (parallelStream + sorted) |
| c361__itens__5-itens-iguais--observabilidade-regime-geral__rep2 | `/api/calculadora/observabilidade/regime-geral` | 200 | 5 | 0 | itens | totais e ordenação de muitos itens (parallelStream + sorted) [repetição] |
| c362__itens__10-itens-iguais--regime-geral | `/api/calculadora/regime-geral` | 200 | 10 | 0 | itens | totais e ordenação de muitos itens (parallelStream + sorted) |
| c363__itens__10-itens-iguais--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 10 | 0 | itens | totais e ordenação de muitos itens (parallelStream + sorted) |
| c364__itens__25-itens-iguais--regime-geral | `/api/calculadora/regime-geral` | 200 | 25 | 0 | itens | totais e ordenação de muitos itens (parallelStream + sorted) |
| c365__itens__50-itens-iguais--regime-geral | `/api/calculadora/regime-geral` | 200 | 50 | 0 | itens | totais e ordenação de muitos itens (parallelStream + sorted) |
| c366__itens__100-itens-iguais--regime-geral | `/api/calculadora/regime-geral` | 200 | 100 | 0 | itens | totais e ordenação de muitos itens (parallelStream + sorted) |
| c367__itens__200-itens-iguais--regime-geral | `/api/calculadora/regime-geral` | 200 | 200 | 0 | itens | totais e ordenação de muitos itens (parallelStream + sorted) |
| c368__itens__itens-mistos-cst--regime-geral | `/api/calculadora/regime-geral` | 200 | 5 | 0 | itens | itens com tratamentos distintos no mesmo documento |
| c369__itens__itens-mistos-cst--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 5 | 0 | itens | itens com tratamentos distintos no mesmo documento |
| c370__itens__numeros-fora-de-ordem--regime-geral | `/api/calculadora/regime-geral` | 200 | 3 | 0 | itens | ordenação por numero na saída |
| c371__itens__numero-duplicado--regime-geral | `/api/calculadora/regime-geral` | 200 | 2 | 0 | itens | dois itens com o mesmo numero |
| c372__itens__numero-duplicado--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 2 | 0 | itens | dois itens com o mesmo numero |
| c373__itens__numero-zero--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | itens | @Min(1) em numero |
| c374__itens__numero-zero--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | itens | @Min(1) em numero |
| c375__itens__numero-grande--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | itens | @Max 9999999 em numero |
| c376__itens__numero-negativo--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | itens | @Min em numero |
| c377__itens__numero-ausente--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | itens | numero obrigatório |
| c378__itens__numero-ausente--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | itens | numero obrigatório |
| c379__itens__um-invalido-entre-validos--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | itens | qual erro prevalece: item 2 inválido |
| c379__itens__um-invalido-entre-validos--regime-geral__rep2 | `/api/calculadora/regime-geral` | 404 |  | 1 | itens | qual erro prevalece: item 2 inválido [repetição] |
| c380__itens__um-invalido-entre-validos--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 3 | 1 | itens | qual erro prevalece: item 2 inválido |
| c380__itens__um-invalido-entre-validos--observabilidade-regime-geral__rep2 | `/api/calculadora/observabilidade/regime-geral` | 200 | 3 | 1 | itens | qual erro prevalece: item 2 inválido [repetição] |
| c381__itens__dois-invalidos-erros-distintos--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | itens | qual exceção sobe com dois itens inválidos (404 x 422) [NÃO DETERMINÍSTICO] |
| c381__itens__dois-invalidos-erros-distintos--regime-geral__rep2 | `/api/calculadora/regime-geral` | 404 |  | 1 | itens | qual exceção sobe com dois itens inválidos (404 x 422) [repetição, NÃO DETERMINÍSTICO] |
| c382__itens__dois-invalidos-erros-distintos--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 3 | 3 | itens | qual exceção sobe com dois itens inválidos (404 x 422) |
| c382__itens__dois-invalidos-erros-distintos--observabilidade-regime-geral__rep2 | `/api/calculadora/observabilidade/regime-geral` | 200 | 3 | 3 | itens | qual exceção sobe com dois itens inválidos (404 x 422) [repetição] |
| c383__itens__dois-invalidos-validacao--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | itens | dois itens com violações de bean validation [NÃO DETERMINÍSTICO] |
| c383__itens__dois-invalidos-validacao--regime-geral__rep2 | `/api/calculadora/regime-geral` | 400 |  | 1 | itens | dois itens com violações de bean validation [repetição, NÃO DETERMINÍSTICO] |
| c384__itens__dois-invalidos-validacao--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 2 | 2 | itens | dois itens com violações de bean validation |
| c384__itens__dois-invalidos-validacao--observabilidade-regime-geral__rep2 | `/api/calculadora/observabilidade/regime-geral` | 200 | 2 | 2 | itens | dois itens com violações de bean validation [repetição] |
| c385__itens__tres-invalidos-ordem-invertida--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | itens | itens inválidos com numero decrescente |
| c385__itens__tres-invalidos-ordem-invertida--regime-geral__rep2 | `/api/calculadora/regime-geral` | 404 |  | 1 | itens | itens inválidos com numero decrescente [repetição] |
| c386__itens__tres-invalidos-ordem-invertida--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 3 | 3 | itens | itens inválidos com numero decrescente |
| c386__itens__tres-invalidos-ordem-invertida--observabilidade-regime-geral__rep2 | `/api/calculadora/observabilidade/regime-geral` | 200 | 3 | 3 | itens | itens inválidos com numero decrescente [repetição] |
| c387__itens__total-soma-nao-arredondada--regime-geral | `/api/calculadora/regime-geral` | 200 | 3 | 0 | itens | total soma escala 8 sem arredondar e só então formata |
| c388__itens__total-soma-nao-arredondada--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 3 | 0 | itens | total soma escala 8 sem arredondar e só então formata |
| c389__itens__itens-2027-com-is-misto--regime-geral | `/api/calculadora/regime-geral` | 200 | 2 | 0 | itens | documento 2027 com itens com e sem IS |
| c390__itens__itens-2027-com-is-misto--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 2 | 0 | itens | documento 2027 com itens com e sem IS |
| c391__nomenclatura__ncm-7-digitos--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | nomenclatura | REG-001/002/003, nomenclatura NCM/NBS e aplicabilidade |
| c392__nomenclatura__ncm-9-digitos--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | nomenclatura | REG-001/002/003, nomenclatura NCM/NBS e aplicabilidade |
| c393__nomenclatura__ncm-letras--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | nomenclatura | REG-001/002/003, nomenclatura NCM/NBS e aplicabilidade |
| c394__nomenclatura__ncm-inexistente--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | nomenclatura | REG-001/002/003, nomenclatura NCM/NBS e aplicabilidade |
| c395__nomenclatura__ncm-vazio--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | nomenclatura | REG-001/002/003, nomenclatura NCM/NBS e aplicabilidade |
| c396__nomenclatura__ncm-espacos--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | nomenclatura | REG-001/002/003, nomenclatura NCM/NBS e aplicabilidade |
| c397__nomenclatura__ncm-pontuada--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | nomenclatura | REG-001/002/003, nomenclatura NCM/NBS e aplicabilidade |
| c398__nomenclatura__ncm-nulo--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | nomenclatura | REG-001/002/003, nomenclatura NCM/NBS e aplicabilidade |
| c399__nomenclatura__ncm-e-nbs--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | nomenclatura | REG-001/002/003, nomenclatura NCM/NBS e aplicabilidade |
| c400__nomenclatura__ncm-e-nbs--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | nomenclatura | REG-001/002/003, nomenclatura NCM/NBS e aplicabilidade |
| c401__nomenclatura__nbs-sem-ncm--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | nomenclatura | REG-001/002/003, nomenclatura NCM/NBS e aplicabilidade |
| c402__nomenclatura__nbs-inexistente--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | nomenclatura | REG-001/002/003, nomenclatura NCM/NBS e aplicabilidade |
| c403__nomenclatura__nbs-8-digitos--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | nomenclatura | REG-001/002/003, nomenclatura NCM/NBS e aplicabilidade |
| c404__nomenclatura__nbs-10-digitos--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | nomenclatura | REG-001/002/003, nomenclatura NCM/NBS e aplicabilidade |
| c405__nomenclatura__nbs-pontuada--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | nomenclatura | REG-001/002/003, nomenclatura NCM/NBS e aplicabilidade |
| c406__nomenclatura__nenhum--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | nomenclatura | REG-001/002/003, nomenclatura NCM/NBS e aplicabilidade |
| c407__nomenclatura__nenhum--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | nomenclatura | REG-001/002/003, nomenclatura NCM/NBS e aplicabilidade |
| c408__nomenclatura__ncm-vazio-e-nbs-vazio--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | nomenclatura | REG-001/002/003, nomenclatura NCM/NBS e aplicabilidade |
| c409__nomenclatura__ncm-capitulo-valido-01--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | nomenclatura | REG-001/002/003, nomenclatura NCM/NBS e aplicabilidade |
| c410__nomenclatura__tpdoc-ncm-nfe--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | nomenclatura | tipo de DFe: REG-028/029/030/031/033 e CAL-007 (NF-e ABI, DERE) |
| c411__nomenclatura__tpdoc-ncm-nfe--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | nomenclatura | tipo de DFe: REG-028/029/030/031/033 e CAL-007 (NF-e ABI, DERE) |
| c412__nomenclatura__tpdoc-nbs-nfe-rejeita--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | nomenclatura | tipo de DFe: REG-028/029/030/031/033 e CAL-007 (NF-e ABI, DERE) |
| c413__nomenclatura__tpdoc-ncm-nfse-rejeita--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | nomenclatura | tipo de DFe: REG-028/029/030/031/033 e CAL-007 (NF-e ABI, DERE) |
| c414__nomenclatura__tpdoc-sem-nomenclatura-nfe--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | nomenclatura | tipo de DFe: REG-028/029/030/031/033 e CAL-007 (NF-e ABI, DERE) |
| c415__nomenclatura__tpdoc-sem-nomenclatura-nfe--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | nomenclatura | tipo de DFe: REG-028/029/030/031/033 e CAL-007 (NF-e ABI, DERE) |
| c416__nomenclatura__tpdoc-sem-nomenclatura-nfce--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | nomenclatura | tipo de DFe: REG-028/029/030/031/033 e CAL-007 (NF-e ABI, DERE) |
| c417__nomenclatura__tpdoc-tpdoc-inexistente-999--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | nomenclatura | tipo de DFe: REG-028/029/030/031/033 e CAL-007 (NF-e ABI, DERE) |
| c418__nomenclatura__tpdoc-tpdoc-zero--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | nomenclatura | tipo de DFe: REG-028/029/030/031/033 e CAL-007 (NF-e ABI, DERE) |
| c419__nomenclatura__tpdoc-tpdoc-negativo--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | nomenclatura | tipo de DFe: REG-028/029/030/031/033 e CAL-007 (NF-e ABI, DERE) |
| c420__nomenclatura__tpdoc-tpdoc-abi-77--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | nomenclatura | tipo de DFe: REG-028/029/030/031/033 e CAL-007 (NF-e ABI, DERE) |
| c421__nomenclatura__tpdoc-tpdoc-dere-94--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | nomenclatura | tipo de DFe: REG-028/029/030/031/033 e CAL-007 (NF-e ABI, DERE) |
| c422__nomenclatura__tpdoc-tpdoc-dere-94--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 422 |  | 1 | nomenclatura | tipo de DFe: REG-028/029/030/031/033 e CAL-007 (NF-e ABI, DERE) |
| c423__nomenclatura__tpdoc-tpdoc-string--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | nomenclatura | tipo de DFe: REG-028/029/030/031/033 e CAL-007 (NF-e ABI, DERE) |
| c424__nomenclatura__tpdoc-tpdoc-decimal--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | nomenclatura | tipo de DFe: REG-028/029/030/031/033 e CAL-007 (NF-e ABI, DERE) |
| c425__validacao__sem-id--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 422 |  | 1 | validacao | id obrigatório |
| c426__validacao__sem-versao--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | validacao | versao obrigatória |
| c427__validacao__sem-versao--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 422 |  | 1 | validacao | versao obrigatória |
| c428__validacao__sem-municipio--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 422 |  | 1 | validacao | municipio obrigatório |
| c429__validacao__sem-itens--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | validacao | itens obrigatório |
| c430__validacao__sem-itens--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 422 |  | 1 | validacao | itens obrigatório |
| c431__validacao__itens-vazio--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 422 |  | 1 | validacao | @NotEmpty itens |
| c432__validacao__itens-nulo--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | validacao | itens nulo |
| c433__validacao__itens-nulo--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 422 |  | 1 | validacao | itens nulo |
| c434__validacao__itens-objeto--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 400 |  | 1 | validacao | itens como objeto |
| c435__validacao__itens-string--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | validacao | itens como string |
| c436__validacao__itens-string--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 400 |  | 1 | validacao | itens como string |
| c437__validacao__item-vazio--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 3 | validacao | item vazio: todos os obrigatórios |
| c438__validacao__item-nulo--regime-geral | `/api/calculadora/regime-geral` | 500 |  | 1 | validacao | item nulo na lista |
| c439__validacao__item-nulo--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 500 |  | 1 | validacao | item nulo na lista |
| c440__validacao__item-numero-decimal--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | validacao | numero decimal |
| c441__validacao__item-sem-cst--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | validacao | cst obrigatório |
| c442__validacao__item-sem-cst--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | validacao | cst obrigatório |
| c443__validacao__item-sem-cclasstrib--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | validacao | cClassTrib obrigatório |
| c444__validacao__cst-2-digitos--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | validacao | @Size(3) + @Pattern(\d+) em cst |
| c445__validacao__cst-2-digitos--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | validacao | @Size(3) + @Pattern(\d+) em cst |
| c446__validacao__cst-letras--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | validacao | @Size(3) + @Pattern(\d+) em cst |
| c447__validacao__cst-letras--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | validacao | @Size(3) + @Pattern(\d+) em cst |
| c448__validacao__cst-numero--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | validacao | @Size(3) + @Pattern(\d+) em cst |
| c449__validacao__cst-vazio--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | validacao | @Size(3) + @Pattern(\d+) em cst |
| c450__validacao__cst-unicode--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | validacao | @Size(3) + @Pattern(\d+) em cst |
| c451__validacao__cclasstrib-5--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | validacao | @Size(6) + @Pattern em cClassTrib |
| c452__validacao__cclasstrib-5--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | validacao | @Size(6) + @Pattern em cClassTrib |
| c453__validacao__cclasstrib-letras--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | validacao | @Size(6) + @Pattern em cClassTrib |
| c454__validacao__cclasstrib-numero--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | validacao | @Size(6) + @Pattern em cClassTrib |
| c455__validacao__cclasstrib-vazio--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | validacao | @Size(6) + @Pattern em cClassTrib |
| c456__validacao__multiplas-violacoes-ordem--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | validacao | ordem das violações do Hibernate Validator (não determinística) [NÃO DETERMINÍSTICO] |
| c456__validacao__multiplas-violacoes-ordem--regime-geral__rep2 | `/api/calculadora/regime-geral` | 400 |  | 1 | validacao | ordem das violações do Hibernate Validator (não determinística) [repetição, NÃO DETERMINÍSTICO] |
| c457__validacao__multiplas-violacoes-ordem--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 422 |  | 3 | validacao | ordem das violações do Hibernate Validator (não determinística) |
| c457__validacao__multiplas-violacoes-ordem--observabilidade-regime-geral__rep2 | `/api/calculadora/observabilidade/regime-geral` | 422 |  | 3 | validacao | ordem das violações do Hibernate Validator (não determinística) [repetição] |
| c458__validacao__multiplas-violacoes-aninhadas--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | validacao | violações aninhadas (IS e aliquotasNominais) [NÃO DETERMINÍSTICO] |
| c458__validacao__multiplas-violacoes-aninhadas--regime-geral__rep2 | `/api/calculadora/regime-geral` | 400 |  | 1 | validacao | violações aninhadas (IS e aliquotasNominais) [repetição, NÃO DETERMINÍSTICO] |
| c459__validacao__multiplas-violacoes-aninhadas--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 10 | validacao | violações aninhadas (IS e aliquotasNominais) [NÃO DETERMINÍSTICO] |
| c459__validacao__multiplas-violacoes-aninhadas--observabilidade-regime-geral__rep2 | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 10 | validacao | violações aninhadas (IS e aliquotasNominais) [repetição, NÃO DETERMINÍSTICO] |
| c460__validacao__multiplas-violacoes-compgov--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | validacao | violações em gCompraGov e itens [NÃO DETERMINÍSTICO] |
| c460__validacao__multiplas-violacoes-compgov--regime-geral__rep2 | `/api/calculadora/regime-geral` | 400 |  | 1 | validacao | violações em gCompraGov e itens [repetição, NÃO DETERMINÍSTICO] |
| c461__validacao__multiplas-violacoes-compgov--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 422 |  | 2 | validacao | violações em gCompraGov e itens |
| c461__validacao__multiplas-violacoes-compgov--observabilidade-regime-geral__rep2 | `/api/calculadora/observabilidade/regime-geral` | 422 |  | 2 | validacao | violações em gCompraGov e itens [repetição] |
| c462__validacao__aliquotas-nominais-acima--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | validacao | aliquotasNominais acima de 100.00 |
| c463__validacao__aliquotas-nominais-zero--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | validacao | aliquotasNominais zeradas |
| c464__validacao__aliquotas-nominais-zero--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | validacao | aliquotasNominais zeradas |
| c465__validacao__aliquotas-nominais-parciais--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | validacao | REG-037 só cbs informado |
| c466__validacao__aliquotas-nominais-vazias--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | validacao | aliquotasNominais objeto vazio |
| c467__validacao__aliquotas-nominais-vazias--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | validacao | aliquotasNominais objeto vazio |
| c468__validacao__aliquotas-nominais-so-ibs--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | validacao | só ibsEstadual/ibsMunicipal sem cbs |
| c469__validacao__aliquotas-nominais-cst410--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | validacao | nominais em CST sem grupo IBS/CBS (2027) |
| c470__validacao__campo-desconhecido--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | validacao | campo desconhecido ignorado (fail-on-unknown=false) |
| c471__validacao__id-gigante--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | validacao | string gigante em id (10 mil caracteres) |
| c472__validacao__id-gigante-100k--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | validacao | string gigante em id (200 mil caracteres) |
| c473__validacao__unidade-gigante--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | validacao | string gigante em unidade |
| c474__validacao__id-vazio--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | validacao | id vazio |
| c475__validacao__id-unicode--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | validacao | id com unicode e caracteres de controle |
| c476__validacao__versao-numero--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | validacao | versao como número |
| c477__validacao__uf-e-municipio-nulos--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 422 |  | 1 | validacao | uf e municipio nulos |
| c478__validacao__profundidade--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | validacao | objeto aninhado profundo em campo desconhecido |
| c479__validacao__numero-gigante-literal--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | validacao | literal numérico com 400 dígitos em baseCalculo |
| c480__validacao__numero-expoente-enorme--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | validacao | expoente enorme em baseCalculo |
| c481__json__vazio--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 400 |  | 1 | json | corpo vazio (HttpMessageNotReadable: Required request body is missing) |
| c482__json__so-espacos--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | json | corpo só com espaços |
| c483__json__so-espacos--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 400 |  | 1 | json | corpo só com espaços |
| c484__json__abre-chave--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | json | JSON truncado |
| c485__json__truncado-no-meio--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | json | JSON truncado no meio de um item |
| c486__json__truncado-no-meio--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 400 |  | 1 | json | JSON truncado no meio de um item |
| c487__json__virgula-final--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | json | vírgula sobrando |
| c488__json__virgula-final--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 400 |  | 1 | json | vírgula sobrando |
| c489__json__aspas-simples--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 400 |  | 1 | json | aspas simples |
| c490__json__sem-aspas-chave--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | json | chave sem aspas |
| c491__json__sem-aspas-chave--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 400 |  | 1 | json | chave sem aspas |
| c492__json__nulo--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | json | corpo null |
| c493__json__lista-vazia--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | json | corpo [] no lugar de objeto |
| c494__json__lista-vazia--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 400 |  | 1 | json | corpo [] no lugar de objeto |
| c495__json__lista-de-objetos--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | json | corpo lista de operações |
| c496__json__lista-de-objetos--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 400 |  | 1 | json | corpo lista de operações |
| c497__json__numero--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | json | corpo número |
| c498__json__string--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | json | corpo string |
| c499__json__string--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 400 |  | 1 | json | corpo string |
| c500__json__booleano--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | json | corpo true |
| c501__json__booleano--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 400 |  | 1 | json | corpo true |
| c502__json__bom--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | json | BOM UTF-8 antes do JSON |
| c503__json__duas-raizes--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | json | dois objetos JSON seguidos |
| c504__json__chave-duplicada--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | json | chave duplicada (última vence?) |
| c505__json__comentario--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | json | comentário em JSON |
| c506__json__xml--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | json | XML com Content-Type JSON |
| c507__json__utf8-invalido--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | json | bytes inválidos |
| c508__json__content-type-texto--regime-geral | `/api/calculadora/regime-geral` | 415 |  | 1 | json | Content-Type text/plain (415) |
| c509__json__content-type-texto--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 415 |  | 1 | json | Content-Type text/plain (415) |
| c510__json__content-type-ausente--regime-geral | `/api/calculadora/regime-geral` | 415 |  | 1 | json | sem Content-Type |
| c511__json__content-type-json-charset--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | json | application/json; charset=utf-8 |
| c512__json__content-type-json-latin1--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | json | application/json; charset=ISO-8859-1 com acento |
| c513__json__content-type-form--regime-geral | `/api/calculadora/regime-geral` | 415 |  | 1 | json | application/x-www-form-urlencoded |
| c514__json__content-type-problem--regime-geral | `/api/calculadora/regime-geral` | 415 |  | 1 | json | application/problem+json |
| c515__nfse__todos-campos--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | subtração de todos os descontos |
| c515__nfse__todos-campos--nfse-base-calculo__rep2 | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | subtração de todos os descontos [repetição] |
| c516__nfse__ano-1--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | limites de ano: <2026, >=2027 (PIS/COFINS), >=2033 (ISS) |
| c517__nfse__ano-2026--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | limites de ano: <2026, >=2027 (PIS/COFINS), >=2033 (ISS) |
| c518__nfse__ano-2027--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | limites de ano: <2026, >=2027 (PIS/COFINS), >=2033 (ISS) |
| c519__nfse__ano-2032--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | limites de ano: <2026, >=2027 (PIS/COFINS), >=2033 (ISS) |
| c520__nfse__ano-2033--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | limites de ano: <2026, >=2027 (PIS/COFINS), >=2033 (ISS) |
| c521__nfse__ano-2099--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | limites de ano: <2026, >=2027 (PIS/COFINS), >=2033 (ISS) |
| c522__nfse__ano-0--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | limites de ano: <2026, >=2027 (PIS/COFINS), >=2033 (ISS) |
| c523__nfse__ano-99999999999--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | limites de ano: <2026, >=2027 (PIS/COFINS), >=2033 (ISS) |
| c524__nfse__ano-2026-pis--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | PIS por ano |
| c525__nfse__ano-2026-iss--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | ISS por ano |
| c526__nfse__ano-2027-pis--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | PIS por ano |
| c527__nfse__ano-2027-iss--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | ISS por ano |
| c528__nfse__ano-2032-pis--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | PIS por ano |
| c529__nfse__ano-2032-iss--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | ISS por ano |
| c530__nfse__ano-2033-pis--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | PIS por ano |
| c531__nfse__ano-2033-iss--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | ISS por ano |
| c532__nfse__ano-2040-pis--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | PIS por ano |
| c533__nfse__ano-2040-iss--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | ISS por ano |
| c534__nfse__2033-iss-e-pis--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | PIS/COFINS antes de ISS |
| c535__nfse__valor-zero--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | valorServico: @Positive, coerção e escala da subtração |
| c536__nfse__valor-negativo--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | valorServico: @Positive, coerção e escala da subtração |
| c537__nfse__valor-muitas-casas--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | valorServico: @Positive, coerção e escala da subtração |
| c538__nfse__valor-cientifica-pequena--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | valorServico: @Positive, coerção e escala da subtração |
| c539__nfse__valor-enorme--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | valorServico: @Positive, coerção e escala da subtração |
| c540__nfse__valor-inteiro-grande--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | valorServico: @Positive, coerção e escala da subtração |
| c541__nfse__valor-string-letras--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | valorServico: @Positive, coerção e escala da subtração |
| c542__nfse__valor-booleano--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | valorServico: @Positive, coerção e escala da subtração |
| c543__nfse__valor-lista--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | valorServico: @Positive, coerção e escala da subtração |
| c544__nfse__sem-ano--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | anoFatoGerador obrigatório |
| c545__nfse__vazio--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | objeto vazio: duas violações em ordem variável [NÃO DETERMINÍSTICO] |
| c545__nfse__vazio--nfse-base-calculo__rep2 | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | objeto vazio: duas violações em ordem variável [repetição, NÃO DETERMINÍSTICO] |
| c546__nfse__ano-string--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | coerção "2026" |
| c547__nfse__ano-nulo--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | anoFatoGerador nulo |
| c548__nfse__descontoIncondicional-nulo--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 500 |  | 1 | nfse | NPE com campo nulo explícito (500) ou aceito |
| c549__nfse__vCalcReeRepRes-nulo--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 500 |  | 1 | nfse | NPE com campo nulo explícito (500) ou aceito |
| c550__nfse__vCalcReeRepRes-negativo--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | @PositiveOrZero |
| c551__nfse__vCalcDedRedIBSCBS-negativo--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | @PositiveOrZero |
| c552__nfse__iss-nulo--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 500 |  | 1 | nfse | NPE com campo nulo explícito (500) ou aceito |
| c553__nfse__pis-nulo--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 500 |  | 1 | nfse | NPE com campo nulo explícito (500) ou aceito |
| c554__nfse__pis-negativo--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | @PositiveOrZero |
| c555__nfse__cofins-negativo--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | @PositiveOrZero |
| c556__nfse__desconto-igual-valor--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | base exatamente zero |
| c557__nfse__escala-1500-menos-15--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | escala da subtração: 1.500 - 1.5 |
| c558__nfse__escala-1-50--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | escala 1.50 - 1.50 |
| c559__nfse__campo-desconhecido--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | campo desconhecido ignorado |
| c560__nfse__json-invalido--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | JSON inválido |
| c561__nfse__corpo-lista--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | corpo lista |
| c562__nfse__corpo-nulo--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | corpo null |
| c563__nfse__sem-content-type--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 415 |  | 1 | nfse | sem Content-Type |
| c564__nfse__string-gigante-em-campo-desconhecido--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | 200 mil caracteres em campo extra |
| c565__nfse__expoente-enorme--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | expoente enorme |
| c566__nfse__2027-pis-zero-decimal--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | PIS 0 como 0.0 |
