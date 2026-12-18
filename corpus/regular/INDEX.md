# Corpus de paridade: regime regular (RTC)

Gerado por POST real contra o serviço Java em produção (`deploy-nfse-prod-a-1`, rede interna), uma chamada por vez.
Rotas enviadas com o context-path `/api`. Corpo de requisição byte a byte igual ao arquivo de entrada (`request.json`).
`itens` = tamanho de `objetos` quando a resposta tem essa lista; `erros` = soma dos `erros` por item mais `errors` do corpo de erro (`ProblemDetail`); `erros` = 1 quando é um ProblemDetail sem lista de erros.
Falhas de rede: nenhuma (53 de 53 chamadas com resposta HTTP). Entradas não enviadas: ver `PENDENTES.md`.

| nome | arquivo de entrada | rota | status HTTP | itens | erros |
|---|---|---|---|---|---|
| calculoscorretos__Teste_000001_2 | `calculoscorretos/Teste_000001_2.json` | `/api/calculadora/regime-geral` | 200 | 1 | 0 |
| calculoscorretos__compras-governamentais__entrada--observabilidade-regime-geral | `calculoscorretos/compras-governamentais/entrada.json` | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 |
| calculoscorretos__compras-governamentais__entrada--regime-geral | `calculoscorretos/compras-governamentais/entrada.json` | `/api/calculadora/regime-geral` | 200 | 1 | 0 |
| calculoscorretos__compras-governamentais__testes__cenario_00_tipo_ente_invalido_input--regime-geral | `calculoscorretos/compras-governamentais/testes/cenario_00_tipo_ente_invalido_input.json` | `/api/calculadora/regime-geral` | 400 | 0 | 1 |
| calculoscorretos__compras-governamentais__testes__cenario_00_tipo_ente_invalido_input--observabilidade-regime-geral | `calculoscorretos/compras-governamentais/testes/cenario_00_tipo_ente_invalido_input.json` | `/api/calculadora/observabilidade/regime-geral` | 400 | 0 | 1 |
| calculoscorretos__compras-governamentais__testes__cenario_00_tipo_operacao_invalido_input--regime-geral | `calculoscorretos/compras-governamentais/testes/cenario_00_tipo_operacao_invalido_input.json` | `/api/calculadora/regime-geral` | 400 | 0 | 1 |
| calculoscorretos__compras-governamentais__testes__cenario_00_tipo_operacao_invalido_input--observabilidade-regime-geral | `calculoscorretos/compras-governamentais/testes/cenario_00_tipo_operacao_invalido_input.json` | `/api/calculadora/observabilidade/regime-geral` | 400 | 0 | 1 |
| calculoscorretos__compras-governamentais__testes__cenario_01_uniao_input--regime-geral | `calculoscorretos/compras-governamentais/testes/cenario_01_uniao_input.json` | `/api/calculadora/regime-geral` | 200 | 1 | 0 |
| calculoscorretos__compras-governamentais__testes__cenario_01_uniao_input--observabilidade-regime-geral | `calculoscorretos/compras-governamentais/testes/cenario_01_uniao_input.json` | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 |
| calculoscorretos__compras-governamentais__testes__cenario_02_estado_input--regime-geral | `calculoscorretos/compras-governamentais/testes/cenario_02_estado_input.json` | `/api/calculadora/regime-geral` | 200 | 1 | 0 |
| calculoscorretos__compras-governamentais__testes__cenario_02_estado_input--observabilidade-regime-geral | `calculoscorretos/compras-governamentais/testes/cenario_02_estado_input.json` | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 |
| calculoscorretos__compras-governamentais__testes__cenario_03_distrito_federal_input--regime-geral | `calculoscorretos/compras-governamentais/testes/cenario_03_distrito_federal_input.json` | `/api/calculadora/regime-geral` | 200 | 1 | 0 |
| calculoscorretos__compras-governamentais__testes__cenario_03_distrito_federal_input--observabilidade-regime-geral | `calculoscorretos/compras-governamentais/testes/cenario_03_distrito_federal_input.json` | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 |
| calculoscorretos__compras-governamentais__testes__cenario_04_municipio_input--regime-geral | `calculoscorretos/compras-governamentais/testes/cenario_04_municipio_input.json` | `/api/calculadora/regime-geral` | 200 | 1 | 0 |
| calculoscorretos__compras-governamentais__testes__cenario_04_municipio_input--observabilidade-regime-geral | `calculoscorretos/compras-governamentais/testes/cenario_04_municipio_input.json` | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 |
| calculoscorretos__compras-governamentais__testes__cenario_05_consorcio_input--regime-geral | `calculoscorretos/compras-governamentais/testes/cenario_05_consorcio_input.json` | `/api/calculadora/regime-geral` | 200 | 1 | 0 |
| calculoscorretos__compras-governamentais__testes__cenario_05_consorcio_input--observabilidade-regime-geral | `calculoscorretos/compras-governamentais/testes/cenario_05_consorcio_input.json` | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 |
| calculoscorretos__compras-governamentais__testes__cenario_06_comite_gestor_input--regime-geral | `calculoscorretos/compras-governamentais/testes/cenario_06_comite_gestor_input.json` | `/api/calculadora/regime-geral` | 200 | 1 | 0 |
| calculoscorretos__compras-governamentais__testes__cenario_06_comite_gestor_input--observabilidade-regime-geral | `calculoscorretos/compras-governamentais/testes/cenario_06_comite_gestor_input.json` | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 |
| calculoscorretos__observabilidade__entrada | `calculoscorretos/observabilidade/entrada.json` | `/api/calculadora/observabilidade/regime-geral` | 200 | 6 | 8 |
| calculoscorretos__observabilidade__entrada_com_erro_422 | `calculoscorretos/observabilidade/entrada_com_erro_422.json` | `/api/calculadora/observabilidade/regime-geral` | 422 | 0 | 1 |
| calculoscorretos__observabilidade__entrada_com_erro_global | `calculoscorretos/observabilidade/entrada_com_erro_global.json` | `/api/calculadora/observabilidade/regime-geral` | 422 | 0 | 1 |
| tpdoc__tpdoc_nfe_200043 | `tpdoc/tpdoc_nfe_200043.json` | `/api/calculadora/regime-geral` | 200 | 1 | 0 |
| tpdoc__tpdoc_observabilidade_vinculo | `tpdoc/tpdoc_observabilidade_vinculo.json` | `/api/calculadora/observabilidade/regime-geral` | 200 | 2 | 1 |
| tpdoc__tpdoc_sem_anexo_000001--observabilidade-regime-geral | `tpdoc/tpdoc_sem_anexo_000001.json` | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 0 |
| tpdoc__tpdoc_sem_anexo_000001--regime-geral | `tpdoc/tpdoc_sem_anexo_000001.json` | `/api/calculadora/regime-geral` | 200 | 1 | 0 |
| validacoes__Teste_validacao_10_SituacaoTributariaNaoEncontradaException | `validacoes/Teste_validacao_10_SituacaoTributariaNaoEncontradaException.json` | `/api/calculadora/regime-geral` | 404 | 0 | 1 |
| validacoes__Teste_validacao_11_NomenclaturaException | `validacoes/Teste_validacao_11_NomenclaturaException.json` | `/api/calculadora/regime-geral` | 200 | 1 | 0 |
| validacoes__Teste_validacao_12_IncompatibilidadeSuspensaoException | `validacoes/Teste_validacao_12_IncompatibilidadeSuspensaoException.json` | `/api/calculadora/regime-geral` | 422 | 0 | 1 |
| validacoes__Teste_validacao_13_TributacaoRegularNaoInformadaException | `validacoes/Teste_validacao_13_TributacaoRegularNaoInformadaException.json` | `/api/calculadora/regime-geral` | 422 | 0 | 1 |
| validacoes__Teste_validacao_14_TributacaoRegularInformadaIndevidamenteException | `validacoes/Teste_validacao_14_TributacaoRegularInformadaIndevidamenteException.json` | `/api/calculadora/regime-geral` | 200 | 1 | 0 |
| validacoes__Teste_validacao_15_ImpostoSeletivoNaoInformadoException | `validacoes/Teste_validacao_15_ImpostoSeletivoNaoInformadoException.json` | `/api/calculadora/regime-geral` | 422 | 0 | 1 |
| validacoes__Teste_validacao_16_ImpostoSeletivoInformadoIndevidamenteException | `validacoes/Teste_validacao_16_ImpostoSeletivoInformadoIndevidamenteException.json` | `/api/calculadora/regime-geral` | 200 | 1 | 0 |
| validacoes__Teste_validacao_17_MunicipioNaoEncontradoException | `validacoes/Teste_validacao_17_MunicipioNaoEncontradoException.json` | `/api/calculadora/regime-geral` | 404 | 0 | 1 |
| validacoes__Teste_validacao_18_UfNaoEncontradaException | `validacoes/Teste_validacao_18_UfNaoEncontradaException.json` | `/api/calculadora/regime-geral` | 404 | 0 | 1 |
| validacoes__Teste_validacao_19_MunicipioNaoPertencenteException | `validacoes/Teste_validacao_19_MunicipioNaoPertencenteException.json` | `/api/calculadora/regime-geral` | 422 | 0 | 1 |
| validacoes__Teste_validacao_1_NcmNaoEncontradaException | `validacoes/Teste_validacao_1_NcmNaoEncontradaException.json` | `/api/calculadora/regime-geral` | 404 | 0 | 1 |
| validacoes__Teste_validacao_21_DataFatoGeradorNaoInformadaException | `validacoes/Teste_validacao_21_DataFatoGeradorNaoInformadaException.json` | `/api/calculadora/regime-geral` | 400 | 0 | 1 |
| validacoes__Teste_validacao_22_ErroFaltaImplementacaoException--observabilidade-regime-geral | `validacoes/Teste_validacao_22_ErroFaltaImplementacaoException.json` | `/api/calculadora/observabilidade/regime-geral` | 200 | 1 | 1 |
| validacoes__Teste_validacao_22_ErroFaltaImplementacaoException--regime-geral | `validacoes/Teste_validacao_22_ErroFaltaImplementacaoException.json` | `/api/calculadora/regime-geral` | 422 | 0 | 1 |
| validacoes__Teste_validacao_23_BaseCalculoNaoInformadaException | `validacoes/Teste_validacao_23_BaseCalculoNaoInformadaException.json` | `/api/calculadora/regime-geral` | 422 | 0 | 1 |
| validacoes__Teste_validacao_24_BaseCalculoInconsistenteException | `validacoes/Teste_validacao_24_BaseCalculoInconsistenteException.json` | `/api/calculadora/regime-geral` | 422 | 0 | 1 |
| validacoes__Teste_validacao_25_BaseCalculoMenorBaseCalculoImpostoSeletivoException | `validacoes/Teste_validacao_25_BaseCalculoMenorBaseCalculoImpostoSeletivoException.json` | `/api/calculadora/regime-geral` | 422 | 0 | 1 |
| validacoes__Teste_validacao_2_NcmNaoVinculadaException | `validacoes/Teste_validacao_2_NcmNaoVinculadaException.json` | `/api/calculadora/regime-geral` | 422 | 0 | 1 |
| validacoes__Teste_validacao_3_NbsNaoEncontradaException | `validacoes/Teste_validacao_3_NbsNaoEncontradaException.json` | `/api/calculadora/regime-geral` | 404 | 0 | 1 |
| validacoes__Teste_validacao_4_NbsNaoVinculadaException | `validacoes/Teste_validacao_4_NbsNaoVinculadaException.json` | `/api/calculadora/regime-geral` | 422 | 0 | 1 |
| validacoes__Teste_validacao_5_NcmNbsNaoInformadasException | `validacoes/Teste_validacao_5_NcmNbsNaoInformadasException.json` | `/api/calculadora/regime-geral` | 200 | 1 | 0 |
| validacoes__Teste_validacao_6_NcmNbsSimultaneasException | `validacoes/Teste_validacao_6_NcmNbsSimultaneasException.json` | `/api/calculadora/regime-geral` | 422 | 0 | 1 |
| validacoes__Teste_validacao_7_ClassificacaoTributariaNaoEncontradaException | `validacoes/Teste_validacao_7_ClassificacaoTributariaNaoEncontradaException.json` | `/api/calculadora/regime-geral` | 404 | 0 | 1 |
| validacoes__Teste_validacao_88 | `validacoes/Teste_validacao_88.json` | `/api/calculadora/regime-geral` | 400 | 0 | 1 |
| validacoes__Teste_validacao_8_ClassificacaoTributariaNaoVinculadaException | `validacoes/Teste_validacao_8_ClassificacaoTributariaNaoVinculadaException.json` | `/api/calculadora/regime-geral` | 422 | 0 | 1 |
| validacoes__Teste_validacao_99 | `validacoes/Teste_validacao_99.json` | `/api/calculadora/regime-geral` | 200 | 1 | 0 |
| validacoes__Teste_validacao_9_AliquotaAdRemNaoEncontradaException | `validacoes/Teste_validacao_9_AliquotaAdRemNaoEncontradaException.json` | `/api/calculadora/regime-geral` | 422 | 0 | 1 |
