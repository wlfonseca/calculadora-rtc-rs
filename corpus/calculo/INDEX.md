# Corpus de paridade: cálculo do regime regular (ampliação)

Gerado por POST real contra o serviço Java em produção (`deploy-nfse-prod-a-1`, rede interna), uma chamada por vez, com pausa. Só POST de cálculo, sem efeitos colaterais.
Rotas com o context-path `/api`. `request.json` é o corpo byte a byte (mesmo para JSON inválido); `response.json` é o corpo exato da resposta (pode estar vazio); `meta.json` traz status, cabeçalhos (content-type, x-calc-*, x-warning-dados-simulados, cache-control), o grupo e o **ramo ou regra** que o caso mira.
Casos com `repete_de` repetem a mesma entrada de outro caso, para detectar não determinismo; `meta.json` registra `nao_deterministico` e `variacao_entre_repeticoes`. O `timestamp` dos ProblemDetail sempre varia (`variavel: ["timestamp"]`).
`itens` = tamanho de `objetos`; `erros` = soma dos `erros` por item mais `errors` do corpo, ou 1 para ProblemDetail sem lista; na NFS-e `itens` = 1 quando há `baseCalculo`.

Total: **50** casos.

## Distribuição

### Por rota

| rota | casos |
|---|---|
| `/api/calculadora/nfse/base-calculo` | 2 |
| `/api/calculadora/observabilidade/regime-geral` | 18 |
| `/api/calculadora/regime-geral` | 30 |

### Por status HTTP

| status | casos |
|---|---|
| 200 | 31 |
| 400 | 9 |
| 404 | 3 |
| 422 | 6 |
| 500 | 1 |

### Rota x status

| rota | status | casos |
|---|---|---|
| `/api/calculadora/nfse/base-calculo` | 200 | 1 |
| `/api/calculadora/nfse/base-calculo` | 400 | 1 |
| `/api/calculadora/observabilidade/regime-geral` | 200 | 14 |
| `/api/calculadora/observabilidade/regime-geral` | 400 | 2 |
| `/api/calculadora/observabilidade/regime-geral` | 422 | 1 |
| `/api/calculadora/observabilidade/regime-geral` | 500 | 1 |
| `/api/calculadora/regime-geral` | 200 | 16 |
| `/api/calculadora/regime-geral` | 400 | 6 |
| `/api/calculadora/regime-geral` | 404 | 3 |
| `/api/calculadora/regime-geral` | 422 | 5 |

### Por grupo

| grupo | casos |
|---|---|
| classificacao | 3 |
| componentes | 3 |
| compragov | 3 |
| datas | 3 |
| desoneracao | 3 |
| diferimento | 3 |
| is | 3 |
| itens | 3 |
| json | 2 |
| monofasia | 3 |
| nfse | 2 |
| nomenclatura | 2 |
| quantidade | 3 |
| reducao | 3 |
| suspensao | 3 |
| uf | 3 |
| validacao | 2 |
| valores | 3 |

### Não determinismo entre repetições

Nenhuma variação além do `timestamp` até agora.

## Casos

| nome | rota | status | itens | erros | grupo | ramo ou regra |
|---|---|---|---|---|---|---|
| c001__valores__base-zero--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c008__valores__base-333-33--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c015__valores__base-cientifica-pequena--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | valores | baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo |
| c029__quantidade__qtd-zero--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | quantidade | quantidade: default 1, @Digits(11,4), formatação de quantidade |
| c034__quantidade__qtd-12-inteiros--regime-geral | `/api/calculadora/regime-geral` | 400 |  | 1 | quantidade | quantidade: default 1, @Digits(11,4), formatação de quantidade |
| c039__quantidade__qtd-cientifica--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | quantidade | quantidade: default 1, @Digits(11,4), formatação de quantidade |
| c049__datas__2025-12-31-com-nominais-correto--regime-geral | `/api/calculadora/regime-geral` | 404 |  | 1 | datas | data do fato gerador: vigência de classificação/alíquotas e REG-036/037 (ano 2027) |
| c057__datas__2027-01-01-com-nominais-correto--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 | datas | data do fato gerador: vigência de classificação/alíquotas e REG-036/037 (ano 2027) |
| c065__datas__2033-12-31-nominais-invertido--regime-geral | `/api/calculadora/regime-geral` | 422 |  | 1 | datas | REG-037 sem alíquotas nominais |
| c083__uf__AM-1300029--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | uf | UF e município válidos por unidade da federação (REG-018/019/020 no caminho feliz) |
| c089__uf__PR-4100103--regime-geral | `/api/calculadora/regime-geral` | 200 | 1 | 0 | uf | UF e município válidos por unidade da federação (REG-018/019/020 no caminho feliz) |
| c095__uf__sem-uf-deriva-do-municipio--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | uf | uf nula: UF derivada do município |
| c109__classificacao__2026-000-000001--observabilidade-regime-geral | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 | classificacao | varredura CST/cClassTrib em 2026: tratamento 3, tipo de alíquota Padrão, CST 000 |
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
| c528__nfse__ano-2032-pis--nfse-base-calculo | `/api/calculadora/nfse/base-calculo` | 400 |  | 1 | nfse | PIS por ano |
