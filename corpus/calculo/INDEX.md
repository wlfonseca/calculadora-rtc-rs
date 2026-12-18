# Corpus de paridade: cálculo do regime regular (ampliação)

Gerado por POST real contra o serviço Java em produção (`deploy-nfse-prod-a-1`, rede interna), uma chamada por vez, com pausa. Só POST de cálculo, sem efeitos colaterais.
Rotas com o context-path `/api`. `request.json` é o corpo byte a byte (mesmo para JSON inválido); `response.json` é o corpo exato da resposta (pode estar vazio); `meta.json` traz status, cabeçalhos (content-type, x-calc-*, x-warning-dados-simulados, cache-control), o grupo e o **ramo ou regra** que o caso mira.
Casos com `repete_de` repetem a mesma entrada de outro caso, para detectar não determinismo; `meta.json` registra `nao_deterministico` e `variacao_entre_repeticoes`. O `timestamp` dos ProblemDetail sempre varia (`variavel: ["timestamp"]`).
`itens` = tamanho de `objetos`; `erros` = soma dos `erros` por item mais `errors` do corpo, ou 1 para ProblemDetail sem lista; na NFS-e `itens` = 1 quando há `baseCalculo`.

Total: **154** casos.

## Distribuição

### Por rota

| rota | casos |
|---|---|
| `/api/calculadora/nfse/base-calculo` | 3 |
| `/api/calculadora/observabilidade/regime-geral` | 44 |
| `/api/calculadora/regime-geral` | 107 |

### Por status HTTP

| status | casos |
|---|---|
| 200 | 94 |
| 400 | 32 |
| 404 | 7 |
| 422 | 20 |
| 500 | 1 |

### Rota x status

| rota | status | casos |
|---|---|---|
| `/api/calculadora/nfse/base-calculo` | 200 | 2 |
| `/api/calculadora/nfse/base-calculo` | 400 | 1 |
| `/api/calculadora/observabilidade/regime-geral` | 200 | 33 |
| `/api/calculadora/observabilidade/regime-geral` | 400 | 4 |
| `/api/calculadora/observabilidade/regime-geral` | 422 | 6 |
| `/api/calculadora/observabilidade/regime-geral` | 500 | 1 |
| `/api/calculadora/regime-geral` | 200 | 59 |
| `/api/calculadora/regime-geral` | 400 | 27 |
| `/api/calculadora/regime-geral` | 404 | 7 |
| `/api/calculadora/regime-geral` | 422 | 14 |

### Por grupo

| grupo | casos |
|---|---|
| classificacao | 8 |
| componentes | 3 |
| compragov | 3 |
| datas | 34 |
| desoneracao | 3 |
| diferimento | 3 |
| is | 3 |
| itens | 3 |
| json | 2 |
| monofasia | 3 |
| nfse | 3 |
| nomenclatura | 2 |
| quantidade | 20 |
| reducao | 3 |
| suspensao | 3 |
| uf | 26 |
| validacao | 2 |
| valores | 30 |

### Não determinismo entre repetições

Nenhuma variação além do `timestamp` até agora.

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
| c127__classificacao__2026-222-222001--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 17, tipo de alíquota Padrão, CST 222 |
| c145__classificacao__2026-811-811001--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | classificacao | varredura CST/cClassTrib em 2026: tratamento 31, tipo de alíquota Sem alíquota, CST 811 |
| c183__componentes__vFrete-isolado-2026-nfe--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | componentes | ElementoBaseCalculo vFrete: composição da base (tpDoc 55, 2026, bem) |
| c192__componentes__vICMS-isolado-2026-nfe--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | componentes | ElementoBaseCalculo vICMS: composição da base (tpDoc 55, 2026, bem) |
| c201__componentes__sem-natureza-sem-ncm-nbs--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | componentes | natureza nula não compõe elementos com natureza |
| c221__is__com-calculo-padrao--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | is | IS tratamento 1: ad valorem + ad rem |
| c234__is__aliq-adrem-negativo--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | is | validação e cálculo das alíquotas nominais do IS |
| c247__is__base-ii-ausente-base-maior--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | is | validarBaseCalculoLegado: REG-023/025/026/027 e derivação da base |
| c276__compragov__ente1-2029--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra governamental ente 1: pTransferenciaCBS em 2029, efetiva x bruta |
| c286__compragov__ente4-2029--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | compragov | compra governamental ente 4: pTransferenciaCBS em 2029, efetiva x bruta |
| c296__compragov__tpoper-0--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | compragov | tpOperGov 1..5 e fora do domínio |
| c316__desoneracao__550001-reg-000--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | desoneracao | exige grupo de desoneração: REG-009/010/012 e troca de CST/cClassTrib |
| c320__desoneracao__550001-reg-sem-cst--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | desoneracao | exige grupo de desoneração: REG-009/010/012 e troca de CST/cClassTrib |
| c324__desoneracao__550001-reg-nulo--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | desoneracao | exige grupo de desoneração: REG-009/010/012 e troca de CST/cClassTrib |
| c334__diferimento__510001-base-0--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | diferimento | diferimento: vDif subtraído duas vezes e piso 0 (CST 510) |
| c336__diferimento__510001-base-33333--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | diferimento | diferimento: vDif subtraído duas vezes e piso 0 (CST 510) |
| c338__diferimento__510001-base-100000099--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | diferimento | diferimento: vDif subtraído duas vezes e piso 0 (CST 510) |
| c342__reducao__222001-metade-0--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | reducao | redução de base baseCalculoInformada*0.5 (tratamento 17) |
| c343__reducao__222001-metade-33333--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | reducao | redução de base baseCalculoInformada*0.5 (tratamento 17) |
| c344__reducao__222001-metade-100000099--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | reducao | redução de base baseCalculoInformada*0.5 (tratamento 17) |
| c349__monofasia__620001-uniforme-setorial--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | monofasia | CAL-007 ajuste incondicional em monofasia |
| c350__monofasia__620001-uniforme-setorial--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | monofasia | CAL-007 ajuste incondicional em monofasia |
| c351__monofasia__620001-2027--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | monofasia | monofasia em 2027 com nominais |
| c353__suspensao__2026-warning-5-cst010--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | suspensao | warning 5: CST 010 em 2026 |
| c354__suspensao__2026-warning-5-cst010--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | suspensao | warning 5: CST 010 em 2026 |
| c355__suspensao__2025-cst221-sem-warning--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | suspensao | CST 221 em 2025 (antes de 2026): sem warning 5 |
| c357__itens__2-itens-iguais--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 2 | 0 | itens | totais e ordenação de muitos itens (parallelStream + sorted) |
| c365__itens__50-itens-iguais--regime-geral | `/api/calculadora/regime-geral` | 200 | 50 | 0 | itens | totais e ordenação de muitos itens (parallelStream + sorted) |
| c373__itens__numero-zero--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | itens | @Min(1) em numero |
| c391__nomenclatura__ncm-7-digitos--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | nomenclatura | REG-001/002/003, nomenclatura NCM/NBS e aplicabilidade |
| c399__nomenclatura__ncm-e-nbs--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | nomenclatura | REG-001/002/003, nomenclatura NCM/NBS e aplicabilidade |
| c425__validacao__sem-id--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 422 |  | 1 | validacao | id obrigatório |
| c439__validacao__item-nulo--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 500 |  | 1 | validacao | item nulo na lista |
| c481__json__vazio--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 400 |  | 1 | json | corpo vazio (HttpMessageNotReadable: Required request body is missing) |
| c489__json__aspas-simples--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 400 |  | 1 | json | aspas simples |
| c515__nfse__todos-campos--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | subtração de todos os descontos |
| c515__nfse__todos-campos--nfse-base-calculo__rep2 | `/api/calculadora/nfse/base-calculo` | 200 | 1 | 0 | nfse | subtração de todos os descontos [repetição] |
| c528__nfse__ano-2032-pis--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | PIS por ano |
