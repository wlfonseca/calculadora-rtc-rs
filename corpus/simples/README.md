# Corpus de paridade: Simples Nacional

498 casos (479 chamadas distintas e 19 repetições) tirados do serviço Java oficial do Simples em execução, em 2026-12-18. Índice completo, distribuição por rota e status e lista de repetições em `INDEX.md`. Cada pasta tem `request.json` (corpo exato do POST; nos GET, `{metodo, rota, query, url}`), `rota.txt`, `response.json` (corpo exato) e `meta.json` (método, status, tamanho, sha256, cabeçalhos relevantes, grupo, ramo mirado, determinismo). Regras do motor: `docs/regras-simples-nacional.md`.

Como foi gerado: `_gerador/gerar-casos.js` monta a lista de casos (entradas apenas), `_gerador/rodar-lote.sh` envia cada lote de dentro do container `deploy-nfse-prod-a-1` para `RTC_SIMPLES_URL` (`http://rtc-simples:8082`), uma chamada por vez com pausa de 120 ms, e `_gerador/lote.js` grava as pastas, compara as repetições e gera o índice. Só cálculo e leitura; nenhum POST altera estado. Sem autenticação.

## Banco de referência

O serviço do Simples lê um SQLite somente leitura que está dentro do container `deploy-rtc-simples-1` (imagem `nfse-rtc-simples:local`, `java -jar /rtc/motor.jar`), em `/rtc/calculadora/db/calculadora-pro.db` (sem volume montado; o arquivo faz parte da imagem, com data de 2026-11-23). Copiado com `docker cp` (leitura) para a VM e daí por `scp` para a cópia local, que fica FORA do git (`*.db` está no `.gitignore`):

- cópia local: `~/repositorios/cw2/referencia-db/simples-referencia.db`
- tamanho: 5664768 bytes
- sha256: `88079e095445171c7410656f97b3cf032f01bc929fe167c65a579ec6bd035c79` (idêntico dentro do container, na VM e na cópia local)
- versão da base: **V0073** (`VERSAO_BASE_DADO`), data 2026-11-09, "Nova tabela de Classificações Tributárias (IT 2025.002 v.1.71), publicada em 30/10/2026." O serviço responde `X-CALC-DB-VERSION: V0073` e `X-CALC-APP-VERSION: 1.0.2`, o que bate com o arquivo.
- não é o `calculadora-pro-V0059.db` do regime regular: o do Simples é mais novo (V0073) e tem as tabelas `*_SIMPLES_NACIONAL`.

Conferência (python3 -I e sqlite3, ambos com `mode=ro`/`-readonly`): abre sem erro, 180 objetos no `sqlite_master`. Tabelas relevantes e linhas: `VERSAO_BASE_DADO` 73, `ATIVIDADE_SIMPLES_NACIONAL` 15, `TIPO_RECEITA_BRUTA_SIMPLES_NACIONAL` 14 (7 padrão e 7 do vocabulário NFSE), `TIPO_DFE_CALCULO_SIMPLES_NACIONAL` 8, `TIPO_DFE_ATIVIDADE_SIMPLES_NACIONAL` 29, `REGIME_APURACAO_SIMPLES_NACIONAL` 5, `ENQUADRAMENTO_REGIME_SIMPLES_NACIONAL` 11, `TRANSICAO_ALIQUOTA_COMPRA_GOV_SIMPLES_NACIONAL` 6, `SITUACAO_ISS_PAR_ALIQUOTA_SIMPLES_NACIONAL` 10, `TIPO_DFE` 18, `CLASSIFICACAO_TRIBUTARIA` 202, `TRATAMENTO_TRIBUTARIO` 43, `NCM` 15162, `NBS` 1237. Também `TIPO_DFE_CLASSIFICACAO`, `TRATAMENTO_CLASSIFICACAO`, `NCM_APLICAVEL` e `NBS_APLICAVEL`.

Se o arquivo sumir do container: reconstruir com a flyway do regime regular (`flyway/sql`, migrações até V0073; o código-fonte recebido só vai até V0059, ver `docs/regras-simples-nacional.md` seção 13 item 2) ou copiar de novo da imagem `nfse-rtc-simples:local` na VM. Conferir sempre o sha256 acima antes de usar.

## Determinismo

As 19 repetições (`__rep2`, `repete_de` no `meta.json`) deram corpo, status e cabeçalhos idênticos, salvo o `timestamp` dos ProblemDetail (campo marcado em `variavel`). Nenhum caso é não determinístico além disso e do cabeçalho `date`, que não é gravado. Corpos 400 de JSON malformado trazem texto de biblioteca (Spring/Jackson) no `detail`, estável entre repetições mas não contratual (doc seção 13 item 13).

## Cobertura e lacunas

Cobertura: todas as rotas do serviço (POST clássico e nao-assistido, GET `erros`, `atividades`, `atividades/{codigo}`, `versao` e `versao/status`), as 15 atividades, anexos I a V, 5 regimes de apuração, tpRBSN 0, 1, 2, 3, 4 e 9 (e o vocabulário NFSE), 8 tpDoc suportados e os não suportados (77, 83, 94 a 97, 66, 75, 76, 92), fator de transição de 2027 a 2040, todos os ramos de `EscolhaParAliquotasService` (PADRAO, ISS_NAO_INCIDE, ISENCAO_MUNICIPAL, ISS_RETIDO, ATIVIDADE_SEM_ISS, ISS_FORA_DO_SIMPLES, ATIVIDADE_NAO_TRIBUTADA, DOCUMENTO), avisos e erros de ISS (VSN-036 a 038, E0536, E0580, E0594), os VSN de VSN-001 a VSN-051 alcançáveis por HTTP e os erros de requisição (corpo vazio, JSON inválido, tipos errados, Content-Type, método).

Ficou de fora (ver o fim de `INDEX.md` e a lista na entrega):

- tpRBSN 5: nenhum `cClassTrib` do banco V0073 tem `CLTR_TPRBSN = 5` (a tabela de efeitos tem a linha, mas nenhuma classificação a usa). Não dá para exercitar o fator 0.5 por HTTP.
- VSN-025 (sem fator de transição) é inalcançável (VSN-015 vem antes); VSN-026, VSN-999, VSN-043, VSN-044, VSN-046 e VSN-048 não apareceram em nenhuma resposta. VSN-028 e VSN-029 pertencem ao cálculo assistido, que não existe neste serviço.
- 500 só o do elemento `null` em `itens` do clássico; as demais causas de 500 (tabela `VERSAO_BASE_DADO` vazia, atividade 09 inconsistente) exigiriam alterar o banco.
- Não há rotas de dados abertos neste serviço: as GET `dados-abertos/*` e `observabilidade/erros` do regime regular dão 404 aqui (casos `get-sondagem`).
- Corpos acima de 8 MiB, concorrência (ordem com muitos itens além de 300) e timeouts não foram exercitados.
- Poda: a lista completa gerada tem mais de 1000 combinações; o gerador mantém 479 por grupo (espaçamento regular mais os casos obrigatórios), logo nem toda combinação de `CRT x tpRegimeIBSCBS x tpRBSN x data` está presente.
