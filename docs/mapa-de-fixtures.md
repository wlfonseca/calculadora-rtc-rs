# Mapa de fixtures da calculadora RTC (testes Java)

Escopo: `regular/src/test` (fixtures em `resources/entradas`, `resources/saidas` e `resources/roc`) e `simples/src/test`. Gerado por leitura estática do código (sem executar os testes). Fonte: cópia de trabalho em `scratchpad/rtc2`.

## Resumo

- `resources/entradas`: 99 arquivos, todos usados por pelo menos um teste. Entre eles há 12 saídas esperadas do compras governamentais (`cenario_*_output_*.json`), lidas por `content().json`.
- `resources/xml`: 17 arquivos (`<tipo>/valido/grupo|nota/*.xml`, para `bpe-tm`, `bpe`, `cte-simplificado`, `cte`, `nf3e`, `nfce`, `nfe`, `nfse`), lidos por `core/util/XmlUtilTest` (`@ParameterizedTest`, 3 casos). [revisado] O mapa original omitia esta pasta e contava `XmlUtilTest` como sem fixture. `resources/application-testes.yml` é a configuração de teste.
- `resources/saidas`: 1 arquivo (`Teste_Varios_Itens.json`), gabarito de duas classes de regressão.
- `resources/roc`: 3 arquivos (`00001_caso_mais_simples.json`, `00002_caso_mais_completo.json`, `00003_financeiras.json`). Nenhum teste Java os referencia.
- `simples/src/test`: não tem fixtures de dados (nem `entradas`, nem `saidas`). Todos os valores estão no código.
- Testes Java sem fixture: [revisado] 69 classes de teste na `regular` (642 métodos de teste), das quais 41 não chamam rota HTTP (chamam service ou domínio direto). O original dizia 72 classes, 649 testes e 42 sem rota, porque contava `CompraGovControllerArquivoTest`, `CompraGovControllerComObservabilidadeArquivoTest` (leem os 20 arquivos de `compras-governamentais/testes`) e `XmlUtilTest` (lê `resources/xml`). "Teste" aqui é método anotado com `@Test` ou `@ParameterizedTest`; um `@ParameterizedTest` conta 1 mesmo executando vários casos (27 deles nas classes sem fixture).
- [revisado] A `regular` tem 156 classes de teste em `src/test/java` (mais `util/AssertUtils.java`, que é só helper): 87 usam fixture (178 métodos) e 69 não (642 métodos). `simples` tem 22 arquivos `.java`: 21 classes de teste e o helper `FontesJava.java`.
- [revisado] Caminhos das tabelas 1 e 3 são relativos a `src/test/java/br/gov/serpro/rtc/` e omitem o segmento `testesintegracao/` (ou `testesunitarios/`). Exemplo: `validacoes/Teste_validacao_10_...` está em `testesintegracao/validacoes/negocio/`, `calculoscorretos/Teste_000001_1` em `testesintegracao/calculoscorretos/cbsibs/cclasstrib_000001/`.

## Como as fixtures são carregadas

- A maioria usa `@Value("classpath:entradas/...")` como parâmetro de `@BeforeEach` ou de método de teste, e desserializa com `ObjectMapper` para `OperacaoInput`, `OperacaoInput` ou outro DTO.
- Testes de `compras-governamentais/testes` não usam `@Value`: `CompraGovControllerArquivoTest` e `CompraGovControllerComObservabilidadeArquivoTest` leem os arquivos por nome com `ClassPathResource` (`TESTS_PATH + filename`), a partir de `@MethodSource`. [revisado] A comparação é `content().json(esperado)` do Spring, que é LENIENTE (campos extras na resposta não reprovam; arrays exigem o mesmo tamanho). Para o corpus de paridade do Rust use comparação estrita: a resposta real do serviço para `cenario_01_uniao_input.json` é idêntica ao arquivo esperado (ver seção Prova de viabilidade). Por isso o grep pelo nome do arquivo não os encontra.
- [revisado] Testes de regressão de `varios_itens` comparam o JSON obtido com o gabarito `saidas/Teste_Varios_Itens.json`, removendo campos recursivamente antes (`removerCamposRecursivamente`) e comparando por um `compararJson` próprio (não é `content().json`). `TesteRegressaoVariosItens` (`calculadoraService.calcularTributos`) ignora `memoriaCalculo` e `calculoSimulado`. `TesteRegressaoVariosItensComObservabilidade` (`observabilidadeService.processarOperacao(operacao, "http://localhost:8080")`) ignora `memoriaCalculo` e `estadoItem`, NÃO `calculoSimulado`. Os dois usam o mesmo gabarito.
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
| 36 | `Teste_Varios_Itens.json` | `calculoscorretos/varios_itens` | `TesteRegressaoVariosItensComObservabilidade` | — (chama service direto: ObservabilidadeService.processarOperacao) | [revisado] compara com gabarito `saidas/Teste_Varios_Itens.json` (exceto `memoriaCalculo` e `estadoItem`; o original dizia `calculoSimulado`) |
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
| 48 | `tpdoc_observabilidade_vinculo.json` | `tpdoc` | `Teste_tpdoc_6_ClassificacaoSemVinculoTipoDfe` | `/calculadora/observabilidade/regime-geral` | [revisado] 2 testes: (a) service `calcularTributos` lança `ClassificacaoTributariaNaoVinculadaTipoDfeException`; (b) HTTP 2xx na observabilidade, com `objetos[0].estadoItem=CALCULADO`, `objetos[1].estadoItem=INCONSISTENCIA_ENTRADA` e `objetos[1].erros[0].code=REG-029` |
| 49 | `tpdoc_sem_anexo_000001.json` | `tpdoc` | `Teste_tpdoc_4_ClassificacaoSemAnexo` | — (chama service direto: calcularTributos) | lança exceção (assertThatThrownBy) |
| 50 | `tpdoc_sem_anexo_000001.json` | `tpdoc` | `Teste_tpdoc_5_TpDocInvalido` | `/calculadora/observabilidade/erros`, `/calculadora/observabilidade/regime-geral`, `/calculadora/regime-geral` | [revisado] 7 testes: service lança `TipoDfeNaoEncontradoException` (e `ErrosCalculoException` na observabilidade); `/calculadora/regime-geral` 4xx com título `Tipo de documento fiscal não encontrado`; `/calculadora/observabilidade/regime-geral` 4xx; `GET /calculadora/observabilidade/erros?codigo=REG-028` (e outros códigos) 2xx |
| 51 | `tpdoc_tributacao_regular.json` | `tpdoc` | `Teste_tpdoc_7_TributacaoRegular` | — (chama service direto: calcularTributos) | lança exceção (assertThatThrownBy) |
| 52 | `Teste_validacao_10_SituacaoTributariaNaoEncontradaException.json` | `validacoes` | `Teste_validacao_10_SituacaoTributariaNaoEncontradaException` | `/calculadora/regime-geral` | título `Situação tributária não encontrada` |
| 53 | `Teste_validacao_11_NomenclaturaException.json` | `validacoes` | `Teste_validacao_11_NomenclaturaException` | `/calculadora/regime-geral` | sem erro: HTTP 2xx ou `doesNotThrowAnyException`, sem arquivo de saída |
| 54 | `Teste_validacao_12_IncompatibilidadeSuspensaoException.json` | `validacoes` | `Teste_validacao_12_IncompatibilidadeSuspensaoException` | `/calculadora/regime-geral` | título `Incompatibilidade com suspensão` |
| 55 | `Teste_validacao_13_TributacaoRegularNaoInformadaException.json` | `validacoes` | `Teste_validacao_13_TributacaoRegularNaoInformadaException` | `/calculadora/regime-geral` | título `Grupo de tributação regular não informado` |
| 56 | `Teste_validacao_14_TributacaoRegularInformadaIndevidamenteException.json` | `validacoes` | `Teste_validacao_14_TributacaoRegularInformadaIndevidamenteException` | `/calculadora/regime-geral` | título `Grupo de tributação regular informado indevidamente` |
| 57 | `Teste_validacao_15_ImpostoSeletivoNaoInformadoException.json` | `validacoes` | `Teste_validacao_15_ImpostoSeletivoNaoInformadoException` | `/calculadora/regime-geral` | título `Dados do Imposto Seletivo não informados` |
| 58 | `Teste_validacao_15_ImpostoSeletivoNaoInformadoException.json` | `validacoes` | `Teste_validacao_AliquotasNominaisPorAnoFatoGerador` | `/calculadora/regime-geral` | [revisado] 9 testes; 4xx com títulos `Alíquotas nominais informadas indevidamente` e `Alíquota do Imposto Seletivo não informada`; há também casos `isOk`; service lança `AliquotasNominaisNaoInformadasException`, `AliquotasNominaisInformadasIndevidamenteException`, `AliquotaImpostoSeletivoNaoInformadaException` |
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
| 84 | `Teste_pedagio_validacao_6_OrigemMunicipioInvalido.json` | `validacoes/pedagio` | `Teste_pedagio_validacao_6_OrigemMunicipioInvalido` | `/calculadora/pedagio` | [revisado] HTTP 404 (`isNotFound`) e título `Município não encontrado`; service lança `MunicipioNaoEncontradoException` |
| 85 | `Teste_pedagio_validacao_7_TrechoMunicipioInvalido.json` | `validacoes/pedagio` | `Teste_pedagio_validacao_7_TrechoMunicipioInvalido` | `/calculadora/pedagio` | [revisado] HTTP 404 (`isNotFound`) e título `Município não encontrado`; service lança `MunicipioNaoEncontradoException` |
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
| `/calculadora/regime-geral` | 1 |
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

[revisado] Contagem corrigida: `CompraGov*ArquivoTest` usam fixtures e saíram desta tabela (`/calculadora/regime-geral` caiu de 2 para 1 e `/calculadora/observabilidade/regime-geral` de 1 para 0). Esta tabela conta CLASSES; os testes por rota estão na Tabela 2b.

Classes sem fixture e sem rota HTTP: 41 (service, domínio, arquitetura, serialização). [revisado] Eram 42 porque `XmlUtilTest` estava aqui.

## Tabela 2b: testes (métodos) por rota na `regular`, incluindo classes com fixture

[revisado, seção nova] Conta métodos `@Test`/`@ParameterizedTest` cujo corpo contém a rota literal (ou a constante que a guarda). É piso, não valor exato: testes que chamam a rota por método auxiliar privado, por `ENDPOINT + ...` ou por `@MethodSource` (`CompraGov*ArquivoTest`, 2 métodos parametrizados cada) ficam subcontados. Por exemplo, os 9 testes de `Teste_validacao_AliquotasNominaisPorAnoFatoGerador` usam a rota `/calculadora/regime-geral` por helper e entram só em parte. Para `simples` não foi feita contagem por método porque as rotas são montadas por constante mais sufixo; use a Tabela 4 (contagem por classe).

| Rota | Métodos de teste |
|---|---|
| `/calculadora/base-calculo/base-calculo-unificada-nfse` | 30 |
| `/calculadora/base-calculo/cbs-ibs-mercadorias` | 8 |
| `/calculadora/base-calculo/is-mercadorias` | 8 |
| `/calculadora/dados-abertos/aliquota-municipio` | 2 |
| `/calculadora/dados-abertos/aliquota-uf` | 2 |
| `/calculadora/dados-abertos/aliquota-uniao` | 2 |
| `/calculadora/dados-abertos/ator/grupos` | 8 |
| `/calculadora/dados-abertos/classificacoes-tributarias/` | 1 |
| `/calculadora/dados-abertos/classificacoes-tributarias/1` | 1 |
| `/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs` | 2 |
| `/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/` | 3 |
| `/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/000` | 1 |
| `/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/010` | 1 |
| `/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/` | 2 |
| `/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/000001` | 3 |
| `/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/410002` | 1 |
| `/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/class-trib/999999` | 3 |
| `/calculadora/dados-abertos/classificacoes-tributarias/cbs-ibs/por-atores` | 10 |
| `/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo` | 1 |
| `/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo/` | 1 |
| `/calculadora/dados-abertos/classificacoes-tributarias/imposto-seletivo/000` | 2 |
| `/calculadora/dados-abertos/classificacoes-tributarias/is/class-trib/` | 4 |
| `/calculadora/dados-abertos/classificacoes-tributarias/is/class-trib/999999` | 3 |
| `/calculadora/dados-abertos/classificacoes-tributarias/nbs` | 1 |
| `/calculadora/dados-abertos/dfe/grupos` | 5 |
| `/calculadora/dados-abertos/fundamentacoes-legais` | 2 |
| `/calculadora/dados-abertos/nbs` | 3 |
| `/calculadora/dados-abertos/nbs-aplicaveis` | 1 |
| `/calculadora/dados-abertos/nbs/lista` | 1 |
| `/calculadora/dados-abertos/ncm` | 3 |
| `/calculadora/dados-abertos/ncm/vigentes` | 5 |
| `/calculadora/dados-abertos/nomenclatura/` | 1 |
| `/calculadora/dados-abertos/nomenclatura/{siglaDfe}/{cClassTrib}` | 12 |
| `/calculadora/dados-abertos/redutores-compra-governamental` | 1 |
| `/calculadora/dados-abertos/situacoes-tributarias/cbs-ibs` | 10 |
| `/calculadora/dados-abertos/situacoes-tributarias/imposto-seletivo` | 2 |
| `/calculadora/dados-abertos/situacoes-tributarias/is` | 7 |
| `/calculadora/dados-abertos/transferencias-cbs` | 1 |
| `/calculadora/dados-abertos/transferencias-ibs` | 1 |
| `/calculadora/dados-abertos/ufs` | 2 |
| `/calculadora/dados-abertos/ufs/municipios` | 2 |
| `/calculadora/dados-abertos/versao` | 1 |
| `/calculadora/nfse/base-calculo` | 4 |
| `/calculadora/nfse/indicador-operacao` | 5 |
| `/calculadora/nfse/indicador-operacao/validate` | 4 |
| `/calculadora/nfse/local-operacao` | 5 |
| `/calculadora/nfse/situacoes-classificacoes-tributarias` | 6 |
| `/calculadora/observabilidade/erros` | 2 |
| `/calculadora/observabilidade/regime-geral` | 9 |
| `/calculadora/pedagio` | 8 |
| `/calculadora/regime-geral` | 42 |
| `/calculadora/xml/generate` | 1 |
| `/calculadora/xml/validate` | 1 |

## Tabela 3: testes Java sem fixture (valores no próprio código)

[revisado] Removidas 3 linhas (`CompraGovControllerArquivoTest`, `CompraGovControllerComObservabilidadeArquivoTest`, `XmlUtilTest`) que usam fixtures. A coluna @Test conta `@Test` + `@ParameterizedTest`. Total: 69 classes, 642 métodos. Os demais números desta tabela foram conferidos contra o Java e batem.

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

Nenhuma classe usa arquivo de entrada ou saída. As 6 classes com `classpath:` só referenciam `application-testes.yml`. [revisado] Conferido: nenhum teste do `simples` lê arquivo JSON/XML; os corpos são montados em código ou em text blocks. `@Test` na coluna inclui `@ParameterizedTest`. Contagens das demais linhas conferidas contra o Java e batem. `FontesJava.java` não tem teste (helper).

| Classe (simples) | Rotas HTTP | @Test | Fixture? |
|---|---|---|---|
| `testesintegracao/ValidacaoNomenclaturaSimplesTest.java` | /calculadora/observabilidade/simples-nacional<br>/calculadora/observabilidade/simples-nacional/nao-assistido | 15 | não (só `application-testes.yml`) |
| `testesintegracao/atividadesimples/AtividadeSimplesControllerTest.java` | [revisado] GET /calculadora/simples-nacional/atividades<br>GET /calculadora/simples-nacional/atividades/{codigo} (ex.: /01, /05, /09, /90, /99, com `data`, `tpDoc`, `cClassTrib`)<br>POST /calculadora/observabilidade/simples-nacional (linha 573) | 31 | não (só `application-testes.yml`) |
| `testesintegracao/simplesnacional/MotivoEstadoSimplesControllerTest.java` | /calculadora/observabilidade/simples-nacional<br>/calculadora/observabilidade/simples-nacional/nao-assistido | 7 (5 `@Test` + 2 `@ParameterizedTest`) | não (só `application-testes.yml`) |
| `testesintegracao/simplesnacional/ParametrizacaoSimplesNacionalTest.java` | — (sem rota) | 17 | não (só `application-testes.yml`) |
| `testesintegracao/simplesnacional/SimplesNacionalControllerTest.java` | POST /calculadora/observabilidade/simples-nacional<br>GET /calculadora/observabilidade/simples-nacional/erros | 28 | não (só `application-testes.yml`) |
| `testesintegracao/simplesnacional/SimplesNacionalNaoAssistidoControllerTest.java` | [revisado] POST /calculadora/observabilidade/simples-nacional/nao-assistido<br>GET /calculadora/observabilidade/simples-nacional/erros<br>GET /api-docs (OpenAPI: confere que `.../simples-nacional` e `.../nao-assistido` têm `post`; o caminho clássico só é lido ali, não é chamado) | 43 (35 `@Test` + 8 `@ParameterizedTest`) | não (só `application-testes.yml`) |
| `testesintegracao/versao/VersaoControllerTest.java` | [revisado] GET /versao (200; cabeçalhos `X-CALC-APP-VERSION`, `X-CALC-DB-VERSION`; campos `versaoApp`, `versaoDb`, `descricaoVersaoDb`, `dataVersaoDb` `\d{4}-\d{2}-\d{2}`, `arquivoDb`=`calculadora-pro.db`, `ambiente`=`testes`)<br>GET /versao/status (404 fora do perfil offline) | 2 | não (só `application-testes.yml`) |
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
| `testesunitarios/simplesnacional/Teste_SimplesNacionalObservabilidadeService.java` | [revisado] — (sem rota HTTP; service com mocks. A URL `.../simples-nacional/erros?codigo=VSN-027` só aparece como valor esperado de `erro.type()`, com prefixo `BASE_URL`) | 36 | não (só `application-testes.yml`) |
| `testesunitarios/versao/Teste_VersaoOfflineService.java` | — (sem rota) | 4 | não (só `application-testes.yml`) |

## Observações

- `Teste_validacao_11_NomenclaturaException.json` tem nome de exceção, mas o teste asserta que não há bloqueio (`doesNotThrowAnyException` e HTTP 2xx). Pelo nome, a leitura é enganosa.
- `Teste_validacao_AliquotasNominaisPorAnoFatoGerador` usa `Teste_validacao_15_ImpostoSeletivoNaoInformadoException.json` só como base no `@BeforeEach`. Os cenários de alíquotas nominais são montados no código (`mudarParaFatoGerador2026()`).
- `Teste_validacao_88` e `Teste_validacao_99` têm nomes sem a exceção esperada. O primeiro só asserta 4xx e o segundo, 2xx.
- `Teste_validacao_23_BaseCalculoNaoInformadaException` reaproveita `calculoscorretos/Teste_000001_2.json` (outra pasta) em um dos métodos.
- [revisado] `calculoscorretos/Teste_000001_2.json` é usado por 4 classes (`Teste_000001_2`, `Teste_000001_9`, `Teste_000001_EquivalenciaAliquotasNominais` e `Teste_validacao_23`); `Teste_000001_1.json` por 2 (`Teste_000001_1` e `Teste_000001_9`).
- Há 4 arquivos chamados `entrada.json` em pastas diferentes (`compras-governamentais`, `observabilidade`, `pedagio`, `xml`). A coluna "Pasta" da tabela 1 os diferencia.
- `Teste_tpdoc_9_RegressaoAnexoVigenciaExcecao` não usa fixture e consulta repositórios direto (`tem(...)`).
- `resources/roc/` não é usado por nenhum teste Java (conferido: nenhuma referência em `.java`, `.xml`, `.yml`, `.md` do módulo `regular`). São entradas `OperacaoInput` completas, úteis como corpus extra de paridade (sem saída esperada). Se for usado por outra ferramenta, não aparece aqui.

## Tabela 5: exceções de domínio e status HTTP dos testes de validação (regular)

[revisado, seção nova] O mapa original só listava o título. Cada classe `Teste_validacao_N_*Exception` tem 2 testes: o do service (`assertThatThrownBy(...).isExactlyInstanceOf(<Exceção>)`) e o do controller (4xx + `$.title`). Exceções verificadas no Java: `NcmNaoEncontradaException` (1), `NcmNaoVinculadaException` (2), `NbsNaoEncontradaException` (3), `NbsNaoVinculadaException` (4), `NcmNbsSimultaneasException` (6; o 5, `NcmNbsNaoInformadas`, só testa HTTP 4xx), `ClassificacaoTributariaNaoEncontradaException` (7), `ClassificacaoTributariaNaoVinculadaSituacaoTributariaException` (8), `AliquotaAdRemNaoEncontradaException` (9), `SituacaoTributariaNaoEncontradaException` (10), `IncompatibilidadeSuspensaoException` (12), `TributacaoRegularNaoInformadaException` (13), `TributacaoRegularInformadaIndevidamenteException` (14), `ImpostoSeletivoNaoInformadoException` (15), `ImpostoSeletivoInformadoIndevidamenteException` (16), `MunicipioNaoEncontradoException` (17), `UfNaoEncontradaException` (18), `MunicipioNaoPertencenteException` (19), `DataFatoGeradorNaoInformadaException` (21), `ErroFaltaImplementacaoException` e `ErrosCalculoException` (22), `BaseCalculoNaoInformadaException` (23), `BaseCalculoInconsistenteException` (24), `BaseCalculoMenorBaseCalculoImpostoSeletivoException` (25). Pedágio: `CampoInvalidoException` (1), `MunicipioNaoPertencenteException` (4, 5), `MunicipioNaoEncontradoException` (6, 7); os casos 2 e 3 só testam HTTP 4xx com título `Campos inválidos.`. tpdoc: `NomenclaturaIncompativelTipoDfeException`, `NcmCompletoNaoInformadoException`, `NomenclaturaObrigatoriaNaoInformadaException`, `NomenclaturaNaoPermitidaTipoDfeException`, `ClassificacaoTributariaNaoVinculadaTipoDfeException`, `ImpostoSeletivoNaoAdmitidoTipoDfeException`, `TipoDfeNaoEncontradoException`.

Os testes só afirmam `is4xxClientError`, exceto os de pedágio 6 e 7 (`isNotFound`). O status exato vem do serviço real. Medido em 2026-12-18 contra o serviço em execução (POST em `/api/calculadora/...`, `Content-Type: application/problem+json`, corpo `{type, title, status, detail, instance, timestamp}`):

| Entrada | Rota | Status real | `type` | `title` | `detail` |
|---|---|---|---|---|---|
| `Teste_validacao_17_MunicipioNaoEncontradoException.json` | `/calculadora/regime-geral` | 404 | `http://rtc-regular/errors/municipio-nao-encontrado` | `Município não encontrado` | `Município de código 9999990 não encontrado` |
| `Teste_validacao_1_NcmNaoEncontradaException.json` | `/calculadora/regime-geral` | 404 | `http://rtc-regular/errors/ncm-nao-encontrada` | `NCM não encontrada` | `NCM de código 99999999 não encontrada para a data 2026-01-01` |
| `Teste_validacao_23_BaseCalculoNaoInformadaException.json` | `/calculadora/regime-geral` | 422 | `http://rtc-regular/errors/base-calculo-nao-informada` | `Base de cálculo não informada` | `A base de cálculo de CBS e IBS deve ser informada quando o grupo do Imposto Seletivo não é informado` |
| `Teste_pedagio_validacao_6_OrigemMunicipioInvalido.json` | `/calculadora/pedagio` | 404 | `http://rtc-regular/errors/municipio-nao-encontrado` | `Município não encontrado` | `Município de código 1234567 não encontrado` |
| `Teste_pedagio_validacao_2_NumeroZero.json` | `/calculadora/pedagio` | 400 | `http://rtc-regular/errors/erro-de-sistema-nao-previsto` | `Campos inválidos.` | `Um ou mais campos são inválidos - [trechos[0].numero: must be greater than or equal to 1] ` (com espaço final) |
| `Teste_validacao_99.json` | `/calculadora/regime-geral` | 200 | n/a | n/a | n/a |

O `instance` ecoa o caminho com `/api` e `timestamp` é volátil (excluir da comparação). A tabela cobre 6 de 40 casos de erro; os demais status ficam "a confirmar" na paridade (o mapeamento exceção para status está no handler de exceções do Java, fora do escopo deste mapa).

## Prova de viabilidade do corpus de paridade (regular, execução real)

[revisado, seção nova] Serviço: `RTC_REGULAR_URL` na rede interna da VM, `POST /api/calculadora/regime-geral`, corpo = o arquivo de `entradas` byte a byte, em 2026-12-18. Três entradas reais, todas com HTTP 200:

1. `calculoscorretos/Teste_000001_1.json` (teste `Teste_000001_1`, asserções inline, service direto). Resposta: `vBC` 200.00; `gIBSUF` pIBSUF 0.10 e vIBSUF 0.20; `gIBSMun` 0.00 e 0.00; `gCBS` pCBS 0.90 e vCBS 1.80; `vIBS` 0.20; `calculoSimulado` false. Bate com as asserções do teste (BC 200.00, CBS 0.90/1.80, IBS UF 0.10/0.20, IBS Mun ZERO).
2. `calculoscorretos/Teste_200002_4.json` (teste `Teste_200002_4`, 38 asserções, service direto, IS mais tributação regular). Resposta: `vBC` 247.30; CBS/IBS UF/IBS Mun 0.00 com valor 0.00; IS `vBCIS` 200.00, `pIS` 13.00, `pISEspec` 21.30, `vIS` 47.30; `gTribRegular` com todas as alíquotas efetivas e valores 0.00 (teste espera ZERO nos seis). Bate.
3. `calculoscorretos/compras-governamentais/testes/cenario_01_uniao_input.json` com saída esperada `cenario_01_uniao_output_regime_geral.json`. A resposta do serviço comparada com o arquivo, em modo leniente (como `content().json`) e também em igualdade estrita de JSON (`==` após parse): zero diferenças nos dois modos.

Conclusões: (a) o corpus é viável pela rota HTTP mesmo para testes Java que chamam o service direto, porque `CalculadoraTributoController.calcularTributos` (`regular/src/main/java/br/gov/serpro/rtc/api/controller/CalculadoraTributoController.java:45-48`) chama `calculadoraService.calcularTributos(operacao)` depois de `@Valid` no `OperacaoInput`; a rota acrescenta a validação de bean (falha vira 400 `Campos inválidos.`), que os testes via service não exercem; (b) as 12 saídas `cenario_*_output_*.json` são gabarito completo e exato; (c) para os demais testes o gabarito é a asserção inline, então o corpus deve ser gerado capturando a resposta do serviço Java real e conferindo contra as asserções do teste; (d) `memoriaCalculo` é texto com valores formatados (`R$ 200.00000000`, `0.900000%`) e precisa ser igual caractere a caractere se o Rust for comparado em modo estrito; (e) a conferência de `observabilidade/regime-geral` e `pedagio` não foi executada aqui (a confirmar).
