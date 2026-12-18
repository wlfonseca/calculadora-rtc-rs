# Mapa de fixtures da calculadora RTC (testes Java)

Escopo: `regular/src/test` (fixtures em `resources/entradas`, `resources/saidas` e `resources/roc`) e `simples/src/test`. Gerado por leitura estática do código (sem executar os testes). Fonte: cópia de trabalho em `scratchpad/rtc2`.

## Resumo

- `resources/entradas`: 99 arquivos, todos usados por pelo menos um teste. Entre eles há 12 saídas esperadas do compras governamentais (`cenario_*_output_*.json`), lidas por `content().json`.
- `resources/saidas`: 1 arquivo (`Teste_Varios_Itens.json`), gabarito de duas classes de regressão.
- `resources/roc`: 3 arquivos (`00001_caso_mais_simples.json`, `00002_caso_mais_completo.json`, `00003_financeiras.json`). Nenhum teste Java os referencia.
- `simples/src/test`: não tem fixtures de dados (nem `entradas`, nem `saidas`). Todos os valores estão no código.
- Testes Java sem fixture: 72 classes de teste na `regular` (649 `@Test` no total), das quais 42 não chamam rota HTTP (chamam service ou domínio direto).

## Como as fixtures são carregadas

- A maioria usa `@Value("classpath:entradas/...")` como parâmetro de `@BeforeEach` ou de método de teste, e desserializa com `ObjectMapper` para `OperacaoInput`, `OperacaoInput` ou outro DTO.
- Testes de `compras-governamentais/testes` não usam `@Value`: `CompraGovControllerArquivoTest` e `CompraGovControllerComObservabilidadeArquivoTest` leem os arquivos por nome com `ClassPathResource` (`TESTS_PATH + filename`), a partir de `@MethodSource`. Por isso o grep pelo nome do arquivo não os encontra.
- Testes de regressão de `varios_itens` comparam o JSON obtido com o gabarito `saidas/Teste_Varios_Itens.json`, ignorando `memoriaCalculo` e `calculoSimulado`.
- Testes de XML usam `Arguments.of("classpath:entradas/xml/...")` em `@ParameterizedTest`.
- Testes de `cbsibs`, `indicadores`, `tpdoc` e a maior parte de `validacoes` não têm arquivo de saída: as asserções estão no código (ex.: `isEqualByComparingTo("200.00")`).

## Tabela 1: arquivos de entrada (uma linha por arquivo × classe)

Rota HTTP é a rota chamada por `mockMvc.perform(post/get(...))`. Quando a classe chama service direto, aparece `— (chama service direto: ...)`. "Saída esperada" é o arquivo ou o título/status que o teste asserta.

| # | Arquivo de entrada | Pasta | Classe de teste | Rota HTTP | Saída esperada / o que asserta |
|---|---|---|---|---|---|
| 1 | `Teste_000001_1.json` | `calculoscorretos` | `Teste_000001_1` | — (chama service direto: calcularTributos) | asserções inline (19) no código, sem arquivo de saída |
| 2 | `Teste_000001_1.json` | `calculoscorretos` | `Teste_000001_9` | — (chama service direto: calcularTributos) | asserções inline (11) no código, sem arquivo de saída |
| 3 | `Teste_000001_2.json` | `calculoscorretos` | `Teste_000001_2` | — (chama service direto: calcularTributos) | asserções inline (26) no código, sem arquivo de saída |
| 4 | `Teste_000001_2.json` | `calculoscorretos` | `Teste_000001_9` | — (chama service direto: calcularTributos) | asserções inline (11) no código, sem arquivo de saída |
| 5 | `Teste_000001_2.json` | `calculoscorretos` | `Teste_000001_EquivalenciaAliquotasNominais` | `/calculadora/regime-geral` | título `Alíquotas nominais não informadas` |
| 6 | `Teste_000001_2.json` | `calculoscorretos` | `Teste_validacao_23_BaseCalculoNaoInformadaException` | `/calculadora/regime-geral` | título `Base de cálculo não informada`; `Campos inválidos.` |
| 7 | `Teste_000001_3.json` | `calculoscorretos` | `Teste_000001_3` | — (chama service direto: calcularTributos) | asserções inline (28) no código, sem arquivo de saída |
| 8 | `Teste_000001_4.json` | `calculoscorretos` | `Teste_000001_4` | — (chama service direto: calcularTributos) | asserções inline (35) no código, sem arquivo de saída |
| 9 | `Teste_000001_5.json` | `calculoscorretos` | `Teste_000001_5` | — (chama service direto: calcularTributos) | asserções inline (19) no código, sem arquivo de saída |
| 10 | `Teste_000001_6.json` | `calculoscorretos` | `Teste_000001_6` | — (chama service direto: calcularTributos) | asserções inline (26) no código, sem arquivo de saída |
| 11 | `Teste_000001_7.json` | `calculoscorretos` | `Teste_000001_7` | — (chama service direto: calcularTributos) | asserções inline (32) no código, sem arquivo de saída |
| 12 | `Teste_000001_8.json` | `calculoscorretos` | `Teste_000001_8` | — (chama service direto: calcularTributos) | asserções inline (38) no código, sem arquivo de saída |
| 13 | `Teste_011002_1.json` | `calculoscorretos` | `Teste_011002_1` | — (chama service direto: calcularTributos) | asserções inline (28) no código, sem arquivo de saída |
| 14 | `Teste_200002_1.json` | `calculoscorretos` | `Teste_200002_1` | — (chama service direto: calcularTributos) | asserções inline (21) no código, sem arquivo de saída |
| 15 | `Teste_200002_2.json` | `calculoscorretos` | `Teste_200002_2` | — (chama service direto: calcularTributos) | asserções inline (27) no código, sem arquivo de saída |
| 16 | `Teste_200002_3.json` | `calculoscorretos` | `Teste_200002_3` | — (chama service direto: calcularTributos) | asserções inline (32) no código, sem arquivo de saída |
| 17 | `Teste_200002_4.json` | `calculoscorretos` | `Teste_200002_4` | — (chama service direto: calcularTributos) | asserções inline (38) no código, sem arquivo de saída |
| 18 | `Teste_200032_1.json` | `calculoscorretos` | `Teste_200032_1` | — (chama service direto: calcularTributos) | asserções inline (28) no código, sem arquivo de saída |
| 19 | `Teste_200032_2.json` | `calculoscorretos` | `Teste_200032_2` | — (chama service direto: calcularTributos) | asserções inline (34) no código, sem arquivo de saída |
| 20 | `Teste_200032_3.json` | `calculoscorretos` | `Teste_200032_3` | — (chama service direto: calcularTributos) | asserções inline (32) no código, sem arquivo de saída |
| 21 | `Teste_200032_4.json` | `calculoscorretos` | `Teste_200032_4` | — (chama service direto: calcularTributos) | asserções inline (38) no código, sem arquivo de saída |
| 22 | `Teste_510002_1.json` | `calculoscorretos` | `Teste_510002_1` | — (chama service direto: calcularTributos) | asserções inline (28) no código, sem arquivo de saída |
| 23 | `Teste_620001_1.json` | `calculoscorretos` | `Teste_620001_1` | — (chama service direto: calcularTributos) | asserções inline (29) no código, sem arquivo de saída |
| 24 | `entrada.json` | `calculoscorretos/compras-governamentais` | `CompraGovControllerComObservabilidadeTest` | `/calculadora/observabilidade/regime-geral` | asserções inline (59) no código, sem arquivo de saída |
| 25 | `entrada.json` | `calculoscorretos/compras-governamentais` | `CompraGovControllerTest` | `/calculadora/regime-geral` | asserções inline (59) no código, sem arquivo de saída |
| 26 | `entrada.json` | `calculoscorretos/compras-governamentais` | `CompraGovServiceComObservabilidadeTest` | — (chama service direto: processarOperacao) | asserções inline (60) no código, sem arquivo de saída |
| 27 | `entrada.json` | `calculoscorretos/compras-governamentais` | `CompraGovServiceTest` | — (chama service direto: calcularTributos) | asserções inline (60) no código, sem arquivo de saída |
| 28 | `entrada.json` | `calculoscorretos/observabilidade` | `ObservabilidadeControllerTest` | `/calculadora/observabilidade/regime-geral` | asserções inline (13) no código, sem arquivo de saída |
| 29 | `entrada.json` | `calculoscorretos/observabilidade` | `ObservabilidadeServiceTest` | — (chama service direto: processarOperacao) | asserções inline (14) no código, sem arquivo de saída |
| 30 | `entrada_com_erro_422.json` | `calculoscorretos/observabilidade` | `ObservabilidadeErroGlobalControllerTest` | `/calculadora/observabilidade/regime-geral` | espera HTTP 4xx/404 sem título fixado, sem arquivo de saída |
| 31 | `entrada_com_erro_422.json` | `calculoscorretos/observabilidade` | `ObservabilidadeErroGlobalServiceTest` | — (chama service direto: processarOperacao) | lança exceção (assertThatThrownBy) |
| 32 | `entrada_com_erro_global.json` | `calculoscorretos/observabilidade` | `ObservabilidadeErroGlobalControllerTest` | `/calculadora/observabilidade/regime-geral` | espera HTTP 4xx/404 sem título fixado, sem arquivo de saída |
| 33 | `entrada_com_erro_global.json` | `calculoscorretos/observabilidade` | `ObservabilidadeErroGlobalServiceTest` | — (chama service direto: processarOperacao) | lança exceção (assertThatThrownBy) |
| 34 | `Teste_totais_1.json` | `calculoscorretos/totais` | `Teste_totais_1` | — (chama service direto: calcularTributos) | asserções inline (60) no código, sem arquivo de saída |
| 35 | `Teste_Varios_Itens.json` | `calculoscorretos/varios_itens` | `TesteRegressaoVariosItens` | — (chama service direto: calcularTributos) | compara com gabarito `saidas/Teste_Varios_Itens.json` (exceto `memoriaCalculo` e `calculoSimulado`) |
| 36 | `Teste_Varios_Itens.json` | `calculoscorretos/varios_itens` | `TesteRegressaoVariosItensComObservabilidade` | — (chama service direto: processarOperacao) | compara com gabarito `saidas/Teste_Varios_Itens.json` (exceto `memoriaCalculo` e `calculoSimulado`) |
| 37 | `Teste_indicador_gRed_1_presente.json` | `indicadores` | `Teste_indicador_gRed_1_presente` | — (chama service direto: calcularTributos) | asserções inline (15) no código, sem arquivo de saída |
| 38 | `Teste_indicador_gRed_2_ausente.json` | `indicadores` | `Teste_indicador_gRed_2_ausente` | — (chama service direto: calcularTributos) | asserções inline (9) no código, sem arquivo de saída |
| 39 | `Teste_indicador_gRed_3_tributacaoRegular.json` | `indicadores` | `Teste_indicador_gRed_3_tributacaoRegular` | — (chama service direto: calcularTributos) | asserções inline (10) no código, sem arquivo de saída |
| 40 | `Teste_indicador_gRed_4_cst515.json` | `indicadores` | `Teste_indicador_gRed_4_cst515` | — (chama service direto: calcularTributos) | asserções inline (14) no código, sem arquivo de saída |
| 41 | `entrada.json` | `pedagio` | `PedagioControllerTest` | `/calculadora/pedagio` | asserções inline (70) no código, sem arquivo de saída |
| 42 | `entrada.json` | `pedagio` | `PedagioServiceTest` | — (chama service direto: calcularCIBS) | asserções inline (69) no código, sem arquivo de saída |
| 43 | `tpdoc_imposto_seletivo_2027.json` | `tpdoc` | `Teste_tpdoc_8_ImpostoSeletivo` | — (chama service direto: calcularTributos) | lança exceção (assertThatThrownBy) |
| 44 | `tpdoc_imposto_seletivo_superfluo_2026.json` | `tpdoc` | `Teste_tpdoc_8_ImpostoSeletivo` | — (chama service direto: calcularTributos) | lança exceção (assertThatThrownBy) |
| 45 | `tpdoc_nfcom_200044.json` | `tpdoc` | `Teste_tpdoc_3_NfcomPermissivoRigido` | — (chama service direto: calcularTributos, validar) | lança exceção (assertThatThrownBy) |
| 46 | `tpdoc_nfe_200043.json` | `tpdoc` | `Teste_tpdoc_1_NfeNomenclaturaNcm` | `/calculadora/regime-geral` | título `Nomenclatura incompatível com o tipo de documento` |
| 47 | `tpdoc_nfse_200043.json` | `tpdoc` | `Teste_tpdoc_2_NfseNomenclaturaMisto` | — (chama service direto: calcularTributos) | lança exceção (assertThatThrownBy) |
| 48 | `tpdoc_observabilidade_vinculo.json` | `tpdoc` | `Teste_tpdoc_6_ClassificacaoSemVinculoTipoDfe` | `/calculadora/observabilidade/regime-geral` | lança exceção (assertThatThrownBy) |
| 49 | `tpdoc_sem_anexo_000001.json` | `tpdoc` | `Teste_tpdoc_4_ClassificacaoSemAnexo` | — (chama service direto: calcularTributos) | lança exceção (assertThatThrownBy) |
| 50 | `tpdoc_sem_anexo_000001.json` | `tpdoc` | `Teste_tpdoc_5_TpDocInvalido` | `/calculadora/observabilidade/erros`, `/calculadora/observabilidade/regime-geral`, `/calculadora/regime-geral` | título `Tipo de documento fiscal não encontrado` |
| 51 | `tpdoc_tributacao_regular.json` | `tpdoc` | `Teste_tpdoc_7_TributacaoRegular` | — (chama service direto: calcularTributos) | lança exceção (assertThatThrownBy) |
| 52 | `Teste_validacao_10_SituacaoTributariaNaoEncontradaException.json` | `validacoes` | `Teste_validacao_10_SituacaoTributariaNaoEncontradaException` | `/calculadora/regime-geral` | título `Situação tributária não encontrada` |
| 53 | `Teste_validacao_11_NomenclaturaException.json` | `validacoes` | `Teste_validacao_11_NomenclaturaException` | `/calculadora/regime-geral` | sem erro: HTTP 2xx ou `doesNotThrowAnyException`, sem arquivo de saída |
| 54 | `Teste_validacao_12_IncompatibilidadeSuspensaoException.json` | `validacoes` | `Teste_validacao_12_IncompatibilidadeSuspensaoException` | `/calculadora/regime-geral` | título `Incompatibilidade com suspensão` |
| 55 | `Teste_validacao_13_TributacaoRegularNaoInformadaException.json` | `validacoes` | `Teste_validacao_13_TributacaoRegularNaoInformadaException` | `/calculadora/regime-geral` | título `Grupo de tributação regular não informado` |
| 56 | `Teste_validacao_14_TributacaoRegularInformadaIndevidamenteException.json` | `validacoes` | `Teste_validacao_14_TributacaoRegularInformadaIndevidamenteException` | `/calculadora/regime-geral` | título `Grupo de tributação regular informado indevidamente` |
| 57 | `Teste_validacao_15_ImpostoSeletivoNaoInformadoException.json` | `validacoes` | `Teste_validacao_15_ImpostoSeletivoNaoInformadoException` | `/calculadora/regime-geral` | título `Dados do Imposto Seletivo não informados` |
| 58 | `Teste_validacao_15_ImpostoSeletivoNaoInformadoException.json` | `validacoes` | `Teste_validacao_AliquotasNominaisPorAnoFatoGerador` | `/calculadora/regime-geral` | título `Alíquotas nominais informadas indevidamente`; `Alíquota do Imposto Seletivo não informada` |
| 59 | `Teste_validacao_16_ImpostoSeletivoInformadoIndevidamenteException.json` | `validacoes` | `Teste_validacao_16_ImpostoSeletivoInformadoIndevidamenteException` | `/calculadora/regime-geral` | título `Dados do Imposto Seletivo informados indevidamente` |
| 60 | `Teste_validacao_17_MunicipioNaoEncontradoException.json` | `validacoes` | `Teste_validacao_17_MunicipioNaoEncontradoException` | `/calculadora/regime-geral` | título `Município não encontrado` |
| 61 | `Teste_validacao_18_UfNaoEncontradaException.json` | `validacoes` | `Teste_validacao_18_UfNaoEncontradaException` | `/calculadora/regime-geral` | título `UF não encontrada` |
| 62 | `Teste_validacao_19_MunicipioNaoPertencenteException.json` | `validacoes` | `Teste_validacao_19_MunicipioNaoPertencenteException` | `/calculadora/regime-geral` | título `Município não pertencente à UF` |
| 63 | `Teste_validacao_1_NcmNaoEncontradaException.json` | `validacoes` | `Teste_validacao_1_NcmNaoEncontradaException` | `/calculadora/regime-geral` | título `NCM não encontrada` |
| 64 | `Teste_validacao_21_DataFatoGeradorNaoInformadaException.json` | `validacoes` | `Teste_validacao_21_DataFatoGeradorNaoInformadaException` | `/calculadora/regime-geral` | título `Data do fato gerador não informada` |
| 65 | `Teste_validacao_22_ErroFaltaImplementacaoException.json` | `validacoes` | `Teste_validacao_22_ErroFaltaImplementacaoException` | `/calculadora/observabilidade/regime-geral`, `/calculadora/regime-geral` | título `Classificação tributária em desenvolvimento` |
| 66 | `Teste_validacao_23_BaseCalculoNaoInformadaException.json` | `validacoes` | `Teste_validacao_23_BaseCalculoNaoInformadaException` | `/calculadora/regime-geral` | título `Base de cálculo não informada`; `Campos inválidos.` |
| 67 | `Teste_validacao_24_BaseCalculoInconsistenteException.json` | `validacoes` | `Teste_validacao_24_BaseCalculoInconsistenteException` | `/calculadora/regime-geral` | título `Base de cálculo inconsistente` |
| 68 | `Teste_validacao_25_BaseCalculoMenorBaseCalculoImpostoSeletivoException.json` | `validacoes` | `Teste_validacao_25_BaseCalculoMenorBaseCalculoImpostoSeletivoException` | `/calculadora/regime-geral` | título `Base de cálculo menor que a base de cálculo do Imposto Seletivo` |
| 69 | `Teste_validacao_2_NcmNaoVinculadaException.json` | `validacoes` | `Teste_validacao_2_NcmNaoVinculadaException` | `/calculadora/regime-geral` | título `NCM não vinculada` |
| 70 | `Teste_validacao_3_NbsNaoEncontradaException.json` | `validacoes` | `Teste_validacao_3_NbsNaoEncontradaException` | `/calculadora/regime-geral` | título `NBS não encontrada` |
| 71 | `Teste_validacao_4_NbsNaoVinculadaException.json` | `validacoes` | `Teste_validacao_4_NbsNaoVinculadaException` | `/calculadora/regime-geral` | título `NBS não vinculada` |
| 72 | `Teste_validacao_5_NcmNbsNaoInformadasException.json` | `validacoes` | `Teste_validacao_5_NcmNbsNaoInformadasException` | `/calculadora/regime-geral` | título `NCM e NBS não informadas` |
| 73 | `Teste_validacao_6_NcmNbsSimultaneasException.json` | `validacoes` | `Teste_validacao_6_NcmNbsSimultaneasException` | `/calculadora/regime-geral` | título `NCM e NBS informadas simultaneamente` |
| 74 | `Teste_validacao_7_ClassificacaoTributariaNaoEncontradaException.json` | `validacoes` | `Teste_validacao_7_ClassificacaoTributariaNaoEncontradaException` | `/calculadora/regime-geral` | título `Classificação tributária não encontrada` |
| 75 | `Teste_validacao_88.json` | `validacoes` | `Teste_validacao_88` | `/calculadora/regime-geral` | espera HTTP 4xx/404 sem título fixado, sem arquivo de saída |
| 76 | `Teste_validacao_8_ClassificacaoTributariaNaoVinculadaException.json` | `validacoes` | `Teste_validacao_8_ClassificacaoTributariaNaoVinculadaException` | `/calculadora/regime-geral` | título `Classificação tributária não vinculada à situação tributária` |
| 77 | `Teste_validacao_99.json` | `validacoes` | `Teste_validacao_99` | `/calculadora/regime-geral` | sem erro: HTTP 2xx ou `doesNotThrowAnyException`, sem arquivo de saída |
| 78 | `Teste_validacao_9_AliquotaAdRemNaoEncontradaException.json` | `validacoes` | `Teste_validacao_9_AliquotaAdRemNaoEncontradaException` | `/calculadora/regime-geral` | título `Alíquota ad rem não encontrada` |
| 79 | `Teste_pedagio_validacao_1_NumeroDuplicado.json` | `validacoes/pedagio` | `Teste_pedagio_validacao_1_NumeroDuplicado` | `/calculadora/pedagio` | título `Campo inválido` |
| 80 | `Teste_pedagio_validacao_2_NumeroZero.json` | `validacoes/pedagio` | `Teste_pedagio_validacao_2_NumeroZero` | `/calculadora/pedagio` | título `Campos inválidos.` |
| 81 | `Teste_pedagio_validacao_3_NumeroNegativo.json` | `validacoes/pedagio` | `Teste_pedagio_validacao_3_NumeroNegativo` | `/calculadora/pedagio` | título `Campos inválidos.` |
| 82 | `Teste_pedagio_validacao_4_OrigemUfMunicipioDivergentes.json` | `validacoes/pedagio` | `Teste_pedagio_validacao_4_OrigemUfMunicipioDivergentes` | `/calculadora/pedagio` | título `Município não pertencente à UF` |
| 83 | `Teste_pedagio_validacao_5_TrechoUfMunicipioDivergentes.json` | `validacoes/pedagio` | `Teste_pedagio_validacao_5_TrechoUfMunicipioDivergentes` | `/calculadora/pedagio` | título `Município não pertencente à UF` |
| 84 | `Teste_pedagio_validacao_6_OrigemMunicipioInvalido.json` | `validacoes/pedagio` | `Teste_pedagio_validacao_6_OrigemMunicipioInvalido` | `/calculadora/pedagio` | título `Município não encontrado` |
| 85 | `Teste_pedagio_validacao_7_TrechoMunicipioInvalido.json` | `validacoes/pedagio` | `Teste_pedagio_validacao_7_TrechoMunicipioInvalido` | `/calculadora/pedagio` | título `Município não encontrado` |
| 86 | `bpe-tm.xml` | `xml` | `XmlControllerValidacaoTest` | `/calculadora/xml/validate` | asserções inline (2) no código, sem arquivo de saída |
| 87 | `bpe-tm.xml` | `xml` | `XmlServiceValidacaoTest` | — (chama service direto: validarXml) | asserções inline (2) no código, sem arquivo de saída |
| 88 | `bpe.xml` | `xml` | `XmlControllerValidacaoTest` | `/calculadora/xml/validate` | asserções inline (2) no código, sem arquivo de saída |
| 89 | `bpe.xml` | `xml` | `XmlServiceValidacaoTest` | — (chama service direto: validarXml) | asserções inline (2) no código, sem arquivo de saída |
| 90 | `cte-simplificado.xml` | `xml` | `XmlControllerValidacaoTest` | `/calculadora/xml/validate` | asserções inline (2) no código, sem arquivo de saída |
| 91 | `cte-simplificado.xml` | `xml` | `XmlServiceValidacaoTest` | — (chama service direto: validarXml) | asserções inline (2) no código, sem arquivo de saída |
| 92 | `cte.xml` | `xml` | `XmlControllerValidacaoTest` | `/calculadora/xml/validate` | asserções inline (2) no código, sem arquivo de saída |
| 93 | `cte.xml` | `xml` | `XmlServiceValidacaoTest` | — (chama service direto: validarXml) | asserções inline (2) no código, sem arquivo de saída |
| 94 | `entrada.json` | `xml` | `XmlControllerGeracaoTest` | `/calculadora/xml/generate` | asserções inline (2) no código, sem arquivo de saída |
| 95 | `entrada.json` | `xml` | `XmlServiceGeracaoTest` | — (chama service direto: gerarXml) | asserções inline (1) no código, sem arquivo de saída |
| 96 | `nf3e.xml` | `xml` | `XmlControllerValidacaoTest` | `/calculadora/xml/validate` | asserções inline (2) no código, sem arquivo de saída |
| 97 | `nf3e.xml` | `xml` | `XmlServiceValidacaoTest` | — (chama service direto: validarXml) | asserções inline (2) no código, sem arquivo de saída |
| 98 | `nfce.xml` | `xml` | `XmlControllerValidacaoTest` | `/calculadora/xml/validate` | asserções inline (2) no código, sem arquivo de saída |
| 99 | `nfce.xml` | `xml` | `XmlServiceValidacaoTest` | — (chama service direto: validarXml) | asserções inline (2) no código, sem arquivo de saída |
| 100 | `nfe.xml` | `xml` | `XmlControllerValidacaoTest` | `/calculadora/xml/validate` | asserções inline (2) no código, sem arquivo de saída |
| 101 | `nfe.xml` | `xml` | `XmlServiceValidacaoTest` | — (chama service direto: validarXml) | asserções inline (2) no código, sem arquivo de saída |
| 102 | `cenario_00_tipo_ente_invalido_input.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerArquivoTest` e `CompraGovControllerComObservabilidadeArquivoTest` | `/calculadora/regime-geral` e `/calculadora/observabilidade/regime-geral` | espera HTTP 4xx (`is4xxClientError`), sem arquivo de saída |
| 103 | `cenario_00_tipo_operacao_invalido_input.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerArquivoTest` e `CompraGovControllerComObservabilidadeArquivoTest` | `/calculadora/regime-geral` e `/calculadora/observabilidade/regime-geral` | espera HTTP 4xx (`is4xxClientError`), sem arquivo de saída |
| 104 | `cenario_01_uniao_input.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerArquivoTest` | `/calculadora/regime-geral` | HTTP 200 e JSON igual a `cenario_01_uniao_output_regime_geral.json` |
| 105 | `cenario_01_uniao_input.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerComObservabilidadeArquivoTest` | `/calculadora/observabilidade/regime-geral` | HTTP 200 e JSON igual a `cenario_01_uniao_output_observabilidade.json` |
| 106 | `cenario_01_uniao_output_observabilidade.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerComObservabilidadeArquivoTest` | `/calculadora/observabilidade/regime-geral` | saída esperada de `cenario_01_uniao_input.json`: `content().json` (JSON comparado, HTTP 200) |
| 107 | `cenario_01_uniao_output_regime_geral.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerArquivoTest` | `/calculadora/regime-geral` | saída esperada de `cenario_01_uniao_input.json`: `content().json` (JSON comparado, HTTP 200) |
| 108 | `cenario_02_estado_input.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerArquivoTest` | `/calculadora/regime-geral` | HTTP 200 e JSON igual a `cenario_02_estado_output_regime_geral.json` |
| 109 | `cenario_02_estado_input.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerComObservabilidadeArquivoTest` | `/calculadora/observabilidade/regime-geral` | HTTP 200 e JSON igual a `cenario_02_estado_output_observabilidade.json` |
| 110 | `cenario_02_estado_output_observabilidade.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerComObservabilidadeArquivoTest` | `/calculadora/observabilidade/regime-geral` | saída esperada de `cenario_02_estado_input.json`: `content().json` (JSON comparado, HTTP 200) |
| 111 | `cenario_02_estado_output_regime_geral.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerArquivoTest` | `/calculadora/regime-geral` | saída esperada de `cenario_02_estado_input.json`: `content().json` (JSON comparado, HTTP 200) |
| 112 | `cenario_03_distrito_federal_input.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerArquivoTest` | `/calculadora/regime-geral` | HTTP 200 e JSON igual a `cenario_03_distrito_federal_output_regime_geral.json` |
| 113 | `cenario_03_distrito_federal_input.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerComObservabilidadeArquivoTest` | `/calculadora/observabilidade/regime-geral` | HTTP 200 e JSON igual a `cenario_03_distrito_federal_output_observabilidade.json` |
| 114 | `cenario_03_distrito_federal_output_observabilidade.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerComObservabilidadeArquivoTest` | `/calculadora/observabilidade/regime-geral` | saída esperada de `cenario_03_distrito_federal_input.json`: `content().json` (JSON comparado, HTTP 200) |
| 115 | `cenario_03_distrito_federal_output_regime_geral.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerArquivoTest` | `/calculadora/regime-geral` | saída esperada de `cenario_03_distrito_federal_input.json`: `content().json` (JSON comparado, HTTP 200) |
| 116 | `cenario_04_municipio_input.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerArquivoTest` | `/calculadora/regime-geral` | HTTP 200 e JSON igual a `cenario_04_municipio_output_regime_geral.json` |
| 117 | `cenario_04_municipio_input.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerComObservabilidadeArquivoTest` | `/calculadora/observabilidade/regime-geral` | HTTP 200 e JSON igual a `cenario_04_municipio_output_observabilidade.json` |
| 118 | `cenario_04_municipio_output_observabilidade.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerComObservabilidadeArquivoTest` | `/calculadora/observabilidade/regime-geral` | saída esperada de `cenario_04_municipio_input.json`: `content().json` (JSON comparado, HTTP 200) |
| 119 | `cenario_04_municipio_output_regime_geral.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerArquivoTest` | `/calculadora/regime-geral` | saída esperada de `cenario_04_municipio_input.json`: `content().json` (JSON comparado, HTTP 200) |
| 120 | `cenario_05_consorcio_input.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerArquivoTest` | `/calculadora/regime-geral` | HTTP 200 e JSON igual a `cenario_05_consorcio_output_regime_geral.json` |
| 121 | `cenario_05_consorcio_input.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerComObservabilidadeArquivoTest` | `/calculadora/observabilidade/regime-geral` | HTTP 200 e JSON igual a `cenario_05_consorcio_output_observabilidade.json` |
| 122 | `cenario_05_consorcio_output_observabilidade.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerComObservabilidadeArquivoTest` | `/calculadora/observabilidade/regime-geral` | saída esperada de `cenario_05_consorcio_input.json`: `content().json` (JSON comparado, HTTP 200) |
| 123 | `cenario_05_consorcio_output_regime_geral.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerArquivoTest` | `/calculadora/regime-geral` | saída esperada de `cenario_05_consorcio_input.json`: `content().json` (JSON comparado, HTTP 200) |
| 124 | `cenario_06_comite_gestor_input.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerArquivoTest` | `/calculadora/regime-geral` | HTTP 200 e JSON igual a `cenario_06_comite_gestor_output_regime_geral.json` |
| 125 | `cenario_06_comite_gestor_input.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerComObservabilidadeArquivoTest` | `/calculadora/observabilidade/regime-geral` | HTTP 200 e JSON igual a `cenario_06_comite_gestor_output_observabilidade.json` |
| 126 | `cenario_06_comite_gestor_output_observabilidade.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerComObservabilidadeArquivoTest` | `/calculadora/observabilidade/regime-geral` | saída esperada de `cenario_06_comite_gestor_input.json`: `content().json` (JSON comparado, HTTP 200) |
| 127 | `cenario_06_comite_gestor_output_regime_geral.json` | `calculoscorretos/compras-governamentais/testes` | `CompraGovControllerArquivoTest` | `/calculadora/regime-geral` | saída esperada de `cenario_06_comite_gestor_input.json`: `content().json` (JSON comparado, HTTP 200) |

## Tabela 2: contagem de classes sem fixture por rota HTTP

Uma classe que chama mais de uma rota conta em cada uma delas.

| Rota HTTP | Classes sem fixture que chamam a rota |
|---|---|
| `/calculadora/dados-abertos/situacoes-tributarias/cbs-ibs` | 3 |
| `/calculadora/dados-abertos/ator/grupos` | 2 |
| `/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs` | 2 |
| `/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/999999` | 2 |
| `/calculadora/dados-abertos/classificacoes-tributarias/is/class-trib/` | 2 |
| `/calculadora/dados-abertos/classificacoes-tributarias/is/class-trib/999999` | 2 |
| `/calculadora/dados-abertos/fundamentacoes-legais` | 2 |
| `/calculadora/dados-abertos/nbs` | 2 |
| `/calculadora/dados-abertos/ncm` | 2 |
| `/calculadora/dados-abertos/nomenclatura/{siglaDfe}/{cClassTrib}` | 2 |
| `/calculadora/dados-abertos/situacoes-tributarias/imposto-seletivo` | 2 |
| `/calculadora/dados-abertos/situacoes-tributarias/is` | 2 |
| `/calculadora/dados-abertos/ufs` | 2 |
| `/calculadora/dados-abertos/ufs/municipios` | 2 |
| `/calculadora/regime-geral` | 2 |
| `/calculadora/base-calculo/base-calculo-unificada-nfse` | 1 |
| `/calculadora/base-calculo/cbs-ibs-mercadorias` | 1 |
| `/calculadora/base-calculo/is-mercadorias` | 1 |
| `/calculadora/dados-abertos/aliquota-municipio` | 1 |
| `/calculadora/dados-abertos/aliquota-uf` | 1 |
| `/calculadora/dados-abertos/aliquota-uniao` | 1 |
| `/calculadora/dados-abertos/classificacoes-tributarias/` | 1 |
| `/calculadora/dados-abertos/classificacoes-tributarias/1` | 1 |
| `/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/` | 1 |
| `/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/000` | 1 |
| `/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/010` | 1 |
| `/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/` | 1 |
| `/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/000001` | 1 |
| `/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/410002` | 1 |
| `/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/por-atores` | 1 |
| `/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo` | 1 |
| `/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo/` | 1 |
| `/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo/000` | 1 |
| `/calculadora/dados-abertos/classificacoes-tributarias/nbs` | 1 |
| `/calculadora/dados-abertos/dfe/grupos` | 1 |
| `/calculadora/dados-abertos/nbs-aplicaveis` | 1 |
| `/calculadora/dados-abertos/nbs/lista` | 1 |
| `/calculadora/dados-abertos/ncm/vigentes` | 1 |
| `/calculadora/dados-abertos/nomenclatura/` | 1 |
| `/calculadora/dados-abertos/redutores-compra-governamental` | 1 |
| `/calculadora/dados-abertos/transferencias-cbs` | 1 |
| `/calculadora/dados-abertos/transferencias-ibs` | 1 |
| `/calculadora/dados-abertos/versao` | 1 |
| `/calculadora/nfse/base-calculo` | 1 |
| `/calculadora/nfse/indicador-operacao` | 1 |
| `/calculadora/nfse/indicador-operacao/validate` | 1 |
| `/calculadora/nfse/local-operacao` | 1 |
| `/calculadora/nfse/situacoes-classificacoes-tributarias` | 1 |
| `/calculadora/observabilidade/regime-geral` | 1 |

Classes sem fixture e sem rota HTTP: 42 (service, domínio, arquitetura, serialização).

## Tabela 3: testes Java sem fixture (valores no próprio código)

| Classe (sem fixture) | Rotas HTTP | @Test |
|---|---|---|
| `basecalculo/Teste_BaseCalculoCibs_Controller.java` | /calculadora/base-calculo/cbs-ibs-mercadorias | 8 |
| `basecalculo/Teste_BaseCalculoIS_Controller.java` | /calculadora/base-calculo/is-mercadorias | 8 |
| `basecalculo/Teste_BaseCalculoUnificadaNfse_Controller.java` | /calculadora/base-calculo/base-calculo-unificada-nfse | 30 |
| `br/gov/serpro/rtc/api/model/input/ComponentesBaseCalculoInputIntegrationTest.java` | — (sem rota HTTP) | 7 |
| `br/gov/serpro/rtc/api/model/input/OperacaoInputTest.java` | — (sem rota HTTP) | 3 |
| `br/gov/serpro/rtc/api/model/input/basecalculo/BaseCalculoUnificadaInputTest.java` | — (sem rota HTTP) | 13 |
| `br/gov/serpro/rtc/api/model/input/basecalculo/ComponentesBaseCalculoInputTest.java` | — (sem rota HTTP) | 16 |
| `br/gov/serpro/rtc/api/model/input/basecalculo/enumeration/ElementoBaseCalculoTest.java` | — (sem rota HTTP) | 2 |
| `br/gov/serpro/rtc/api/model/output/versaooffline/VersaoOfflineOutputTest.java` | — (sem rota HTTP) | 11 |
| `br/gov/serpro/rtc/api/model/roc/IBSCBSTotalDomainTest.java` | — (sem rota HTTP) | 1 |
| `br/gov/serpro/rtc/api/model/roc/MonofasiaDomainTest.java` | — (sem rota HTTP) | 6 |
| `br/gov/serpro/rtc/api/model/roc/TributacaoCompraGovernamentalDomainTest.java` | — (sem rota HTTP) | 10 |
| `br/gov/serpro/rtc/api/model/roc/reduce/CBSTotalAccumulatorTest.java` | — (sem rota HTTP) | 6 |
| `br/gov/serpro/rtc/api/model/roc/reduce/IBSMunTotalAccumulatorTest.java` | — (sem rota HTTP) | 6 |
| `br/gov/serpro/rtc/api/model/roc/reduce/IBSUFTotalAccumulatorTest.java` | — (sem rota HTTP) | 6 |
| `br/gov/serpro/rtc/api/model/roc/reduce/MonofasiaTotalAccumulatorTest.java` | — (sem rota HTTP) | 6 |
| `br/gov/serpro/rtc/config/serializer/BigDecimalTDec1104OpRTCSerializerTest.java` | — (sem rota HTTP) | 1 |
| `br/gov/serpro/rtc/config/serializer/LocalDateCustomDeserializerTest.java` | — (sem rota HTTP) | 2 |
| `br/gov/serpro/rtc/config/serializer/OffsetDateTimeCustomDeserializerApiIntegrationTest.java` | /calculadora/regime-geral | 2 |
| `br/gov/serpro/rtc/config/serializer/OffsetDateTimeCustomDeserializerJacksonConfigTest.java` | — (sem rota HTTP) | 2 |
| `br/gov/serpro/rtc/config/serializer/OffsetDateTimeCustomDeserializerTest.java` | — (sem rota HTTP) | 2 |
| `br/gov/serpro/rtc/core/util/XmlUtilTest.java` | — (sem rota HTTP) | 3 |
| `br/gov/serpro/rtc/domain/service/AvisoDadosSimuladosServiceTest.java` | — (sem rota HTTP) | 4 |
| `br/gov/serpro/rtc/domain/service/ProcessamentoItemServiceTest.java` | — (sem rota HTTP) | 16 |
| `br/gov/serpro/rtc/domain/service/basecalculo/BaseCalculoUnificadaServiceTest.java` | — (sem rota HTTP) | 9 |
| `br/gov/serpro/rtc/domain/service/calculotributo/Teste_CalculoCbsIbsService_BuscarAliquotaPadrao.java` | — (sem rota HTTP) | 14 |
| `br/gov/serpro/rtc/testesunitarios/collector/Teste_GlobalCollector.java` | — (sem rota HTTP) | 9 |
| `br/gov/serpro/rtc/testesunitarios/domain/Teste_CreditoPresumidoOperacaoDomain.java` | — (sem rota HTTP) | 11 |
| `br/gov/serpro/rtc/testesunitarios/domain/Teste_EstornoCreditoAccumulator.java` | — (sem rota HTTP) | 8 |
| `br/gov/serpro/rtc/testesunitarios/domain/Teste_IBSCBSDomain.java` | — (sem rota HTTP) | 9 |
| `br/gov/serpro/rtc/testesunitarios/domain/Teste_MonofasiaDomainExpanded.java` | — (sem rota HTTP) | 14 |
| `br/gov/serpro/rtc/testesunitarios/domain/Teste_ObjetoDomain.java` | — (sem rota HTTP) | 5 |
| `br/gov/serpro/rtc/testesunitarios/domain/Teste_TributoTotalPedagioOutput.java` | — (sem rota HTTP) | 4 |
| `br/gov/serpro/rtc/testesunitarios/domain/Teste_TributosDomain.java` | — (sem rota HTTP) | 6 |
| `br/gov/serpro/rtc/testesunitarios/dto/Teste_AliquotaResultadoDTO.java` | — (sem rota HTTP) | 38 |
| `br/gov/serpro/rtc/testesunitarios/exception/Teste_ConcreteException.java` | — (sem rota HTTP) | 35 |
| `br/gov/serpro/rtc/testesunitarios/service/NcmServiceTest.java` | — (sem rota HTTP) | 5 |
| `br/gov/serpro/rtc/testesunitarios/service/Teste_AvaliadorExpressaoAritmetica.java` | — (sem rota HTTP) | 5 |
| `br/gov/serpro/rtc/testesunitarios/service/Teste_BaseCalculoService_CalcularCibs.java` | — (sem rota HTTP) | 32 |
| `br/gov/serpro/rtc/testesunitarios/service/Teste_BaseCalculoService_CalcularISMercadorias.java` | — (sem rota HTTP) | 22 |
| `br/gov/serpro/rtc/testesunitarios/service/Teste_DadosAbertosService_ConsultarAliquota.java` | — (sem rota HTTP) | 11 |
| `br/gov/serpro/rtc/testesunitarios/service/Teste_NcmNbsAplicavelService_TabelaVerdade.java` | — (sem rota HTTP) | 10 |
| `br/gov/serpro/rtc/testesunitarios/service/Teste_NfseService_CalcularBaseCalculo.java` | — (sem rota HTTP) | 28 |
| `br/gov/serpro/rtc/testesunitarios/service/Teste_PedagioService_BuscarAliquotaPadrao.java` | — (sem rota HTTP) | 10 |
| `calculoscorretos/comprasgovernamentais/CompraGovControllerArquivoTest.java` | /calculadora/regime-geral | 2 |
| `calculoscorretos/comprasgovernamentais/CompraGovControllerComObservabilidadeArquivoTest.java` | /calculadora/observabilidade/regime-geral | 2 |
| `dadosabertos/Teste_dadosabertos_10_classificacaoUnicaCbsIbs.java` | /calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/000001<br>/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/410002<br>/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/999999 | 6 |
| `dadosabertos/Teste_dadosabertos_11_situacaoClassificacaoAninhada.java` | /calculadora/dados-abertos/situacoes-tributarias/cbs-ibs<br>/calculadora/dados-abertos/situacoes-tributarias/is | 12 |
| `dadosabertos/Teste_dadosabertos_13_classificacaoUnicaIs.java` | /calculadora/dados-abertos/classificacoes-tributarias/is/class-trib/<br>/calculadora/dados-abertos/classificacoes-tributarias/is/class-trib/999999 | 5 |
| `dadosabertos/Teste_dadosabertos_14_tiposDfeAgrupados.java` | /calculadora/dados-abertos/dfe/grupos | 5 |
| `dadosabertos/Teste_dadosabertos_15_atoresAgrupados.java` | /calculadora/dados-abertos/ator/grupos | 7 |
| `dadosabertos/Teste_dadosabertos_16_classificacoesPorAtores.java` | /calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs<br>/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/por-atores | 10 |
| `dadosabertos/Teste_dadosabertos_1_consultarUfs.java` | /calculadora/dados-abertos/ufs | 1 |
| `dadosabertos/Teste_dadosabertos_2_consultarMunicipiosPorSiglaUf.java` | /calculadora/dados-abertos/ufs/municipios | 1 |
| `dadosabertos/Teste_dadosabertos_3_consultarSituacoesTributariasCbsIbs.java` | /calculadora/dados-abertos/situacoes-tributarias/cbs-ibs | 1 |
| `dadosabertos/Teste_dadosabertos_4_consultarClassificacoesTributariasPorIdSituacaoTributaria.java` | /calculadora/dados-abertos/classificacoes-tributarias/1 | 1 |
| `dadosabertos/Teste_dadosabertos_5_consultarSituacoesTributariasImpostoSeletivo.java` | /calculadora/dados-abertos/situacoes-tributarias/imposto-seletivo | 1 |
| `dadosabertos/Teste_dadosabertos_6_consultarNcm.java` | /calculadora/dados-abertos/ncm | 2 |
| `dadosabertos/Teste_dadosabertos_7_consultarNbs.java` | /calculadora/dados-abertos/nbs | 2 |
| `dadosabertos/Teste_dadosabertos_8_consultarFundamentacoesLegais.java` | /calculadora/dados-abertos/fundamentacoes-legais | 1 |
| `dadosabertos/Teste_dadosabertos_9_classificacoesTributariasPorCst.java` | /calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/000<br>/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/010<br>/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo/000 | 4 |
| `dadosabertos/Teste_nomenclatura_12_determinarNomenclatura.java` | /calculadora/dados-abertos/nomenclatura/{siglaDfe}/{cClassTrib} | 12 |
| `dadosabertos/Teste_nomenclatura_13_obrigatoriedade.java` | /calculadora/dados-abertos/nomenclatura/{siglaDfe}/{cClassTrib} | 11 |
| `dadosabertos/controller/DadosAbertosControllerTest.java` | /calculadora/dados-abertos/aliquota-municipio<br>/calculadora/dados-abertos/aliquota-uf<br>/calculadora/dados-abertos/aliquota-uniao<br>/calculadora/dados-abertos/ator/grupos<br>/calculadora/dados-abertos/classificacoes-tributarias/<br>/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs<br>/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/<br>/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/<br>/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/999999<br>/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo<br>/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo/<br>/calculadora/dados-abertos/classificacoes-tributarias/is/class-trib/<br>/calculadora/dados-abertos/classificacoes-tributarias/is/class-trib/999999<br>/calculadora/dados-abertos/classificacoes-tributarias/nbs<br>/calculadora/dados-abertos/fundamentacoes-legais<br>/calculadora/dados-abertos/nbs<br>/calculadora/dados-abertos/nbs-aplicaveis<br>/calculadora/dados-abertos/nbs/lista<br>/calculadora/dados-abertos/ncm<br>/calculadora/dados-abertos/nomenclatura/<br>/calculadora/dados-abertos/redutores-compra-governamental<br>/calculadora/dados-abertos/situacoes-tributarias/cbs-ibs<br>/calculadora/dados-abertos/situacoes-tributarias/imposto-seletivo<br>/calculadora/dados-abertos/situacoes-tributarias/is<br>/calculadora/dados-abertos/transferencias-cbs<br>/calculadora/dados-abertos/transferencias-ibs<br>/calculadora/dados-abertos/ufs<br>/calculadora/dados-abertos/ufs/municipios<br>/calculadora/dados-abertos/versao | 37 |
| `dadosabertos/controller/DadosAbertosNcmVigentesControllerIT.java` | /calculadora/dados-abertos/ncm/vigentes | 5 |
| `dadosabertos/controller/DadosAbertosServiceTest.java` | — (sem rota HTTP) | 36 |
| `nfse/Teste_nfse_1_consultarIndicadoresOperacao.java` | /calculadora/nfse/indicador-operacao | 5 |
| `nfse/Teste_nfse_2_consultarLocalOperacao.java` | /calculadora/nfse/local-operacao | 5 |
| `nfse/Teste_nfse_3_calcularBaseCalculo.java` | /calculadora/nfse/base-calculo | 4 |
| `nfse/Teste_nfse_4_validarIndicadorOperacao.java` | /calculadora/nfse/indicador-operacao/validate | 4 |
| `nfse/Teste_nfse_5_consultarSituacoesClassificacoes.java` | /calculadora/nfse/situacoes-classificacoes-tributarias | 6 |
| `tpdoc/Teste_tpdoc_9_RegressaoAnexoVigenciaExcecao.java` | — (sem rota HTTP) | 5 |

## Tabela 4: simples/src/test

Nenhuma classe usa arquivo de entrada ou saída. As 6 classes com `classpath:` só referenciam `application-testes.yml`.

| Classe (simples) | Rotas HTTP | @Test | Fixture? |
|---|---|---|---|
| `testesintegracao/ValidacaoNomenclaturaSimplesTest.java` | /calculadora/observabilidade/simples-nacional<br>/calculadora/observabilidade/simples-nacional/nao-assistido | 15 | não (só `application-testes.yml`) |
| `testesintegracao/atividadesimples/AtividadeSimplesControllerTest.java` | /calculadora/observabilidade/simples-nacional<br>/calculadora/simples-nacional/atividades | 31 | não (só `application-testes.yml`) |
| `testesintegracao/simplesnacional/MotivoEstadoSimplesControllerTest.java` | /calculadora/observabilidade/simples-nacional<br>/calculadora/observabilidade/simples-nacional/nao-assistido | 7 | não (só `application-testes.yml`) |
| `testesintegracao/simplesnacional/ParametrizacaoSimplesNacionalTest.java` | — (sem rota) | 17 | não (só `application-testes.yml`) |
| `testesintegracao/simplesnacional/SimplesNacionalControllerTest.java` | /calculadora/observabilidade/simples-nacional<br>/calculadora/observabilidade/simples-nacional/erros | 28 | não (só `application-testes.yml`) |
| `testesintegracao/simplesnacional/SimplesNacionalNaoAssistidoControllerTest.java` | /calculadora/observabilidade/simples-nacional<br>/calculadora/observabilidade/simples-nacional/erros<br>/calculadora/observabilidade/simples-nacional/nao-assistido | 43 | não (só `application-testes.yml`) |
| `testesintegracao/versao/VersaoControllerTest.java` | — (sem rota) | 2 | não (só `application-testes.yml`) |
| `testesunitarios/arquitetura/FontesJava.java` | — (sem rota) | 0 | não (só `application-testes.yml`) |
| `testesunitarios/arquitetura/Teste_DependenciasNucleo.java` | — (sem rota) | 2 | não (só `application-testes.yml`) |
| `testesunitarios/atividadesimples/Teste_AtividadeSimplesService.java` | — (sem rota) | 17 | não (só `application-testes.yml`) |
| `testesunitarios/atividadesimples/Teste_DerivacaoAnexosSimples.java` | — (sem rota) | 14 | não (só `application-testes.yml`) |
| `testesunitarios/nomenclatura/Teste_NcmNbsAplicavelService_TabelaVerdade.java` | — (sem rota) | 4 | não (só `application-testes.yml`) |
| `testesunitarios/nomenclatura/Teste_ValidacaoNomenclaturaService.java` | — (sem rota) | 6 | não (só `application-testes.yml`) |
| `testesunitarios/shared/Teste_ArquiteturaArredondamento.java` | — (sem rota) | 2 | não (só `application-testes.yml`) |
| `testesunitarios/shared/Teste_ArredondamentoUtils.java` | — (sem rota) | 16 | não (só `application-testes.yml`) |
| `testesunitarios/shared/Teste_ArredondamentoUtilsCopiaUnica.java` | — (sem rota) | 2 | não (só `application-testes.yml`) |
| `testesunitarios/simplesnacional/Teste_EfeitosPorFamiliaSimples.java` | — (sem rota) | 30 | não (só `application-testes.yml`) |
| `testesunitarios/simplesnacional/Teste_EscolhaParAliquotasService.java` | — (sem rota) | 25 | não (só `application-testes.yml`) |
| `testesunitarios/simplesnacional/Teste_ItemSimplesJsonAliasTest.java` | — (sem rota) | 1 | não (só `application-testes.yml`) |
| `testesunitarios/simplesnacional/Teste_SimplesNacionalCalculoService.java` | — (sem rota) | 20 | não (só `application-testes.yml`) |
| `testesunitarios/simplesnacional/Teste_SimplesNacionalObservabilidadeService.java` | /calculadora/observabilidade/simples-nacional/erros | 36 | não (só `application-testes.yml`) |
| `testesunitarios/versao/Teste_VersaoOfflineService.java` | — (sem rota) | 4 | não (só `application-testes.yml`) |

## Observações

- `Teste_validacao_11_NomenclaturaException.json` tem nome de exceção, mas o teste asserta que não há bloqueio (`doesNotThrowAnyException` e HTTP 2xx). Pelo nome, a leitura é enganosa.
- `Teste_validacao_AliquotasNominaisPorAnoFatoGerador` usa `Teste_validacao_15_ImpostoSeletivoNaoInformadoException.json` só como base no `@BeforeEach`. Os cenários de alíquotas nominais são montados no código (`mudarParaFatoGerador2026()`).
- `Teste_validacao_88` e `Teste_validacao_99` têm nomes sem a exceção esperada. O primeiro só asserta 4xx e o segundo, 2xx.
- `Teste_validacao_23_BaseCalculoNaoInformadaException` reaproveita `calculoscorretos/Teste_000001_2.json` (outra pasta) em um dos métodos.
- `calculoscorretos/Teste_000001_2.json` é usado por 3 classes (`Teste_000001_9`, `Teste_000001_EquivalenciaAliquotasNominais` e `Teste_validacao_23`).
- Há 4 arquivos chamados `entrada.json` em pastas diferentes (`compras-governamentais`, `observabilidade`, `pedagio`, `xml`). A coluna "Pasta" da tabela 1 os diferencia.
- `Teste_tpdoc_9_RegressaoAnexoVigenciaExcecao` não usa fixture e consulta repositórios direto (`tem(...)`).
- `resources/roc/` não é usado por nenhum teste Java. Se for usado por outra ferramenta, não aparece aqui.
