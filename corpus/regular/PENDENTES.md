# Entradas pendentes (não enviadas)

Arquivos de `resources/entradas` sem execução neste corpus. Motivos: (a) sem rota HTTP no mapa (só chamam service direto); (b) rota fora da lista autorizada nesta rodada (`/api/calculadora/pedagio`, `/api/calculadora/xml/*`); (c) gabarito de saída esperada, não é requisição.

| arquivo | motivo |
|---|---|
| `calculoscorretos/Teste_000001_1.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `calculoscorretos/Teste_000001_3.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `calculoscorretos/Teste_000001_4.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `calculoscorretos/Teste_000001_5.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `calculoscorretos/Teste_000001_6.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `calculoscorretos/Teste_000001_7.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `calculoscorretos/Teste_000001_8.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `calculoscorretos/Teste_011002_1.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `calculoscorretos/Teste_200002_1.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `calculoscorretos/Teste_200002_2.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `calculoscorretos/Teste_200002_3.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `calculoscorretos/Teste_200002_4.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `calculoscorretos/Teste_200032_1.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `calculoscorretos/Teste_200032_2.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `calculoscorretos/Teste_200032_3.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `calculoscorretos/Teste_200032_4.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `calculoscorretos/Teste_510002_1.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `calculoscorretos/Teste_620001_1.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `calculoscorretos/compras-governamentais/testes/cenario_01_uniao_output_observabilidade.json` | saida esperada (gabarito) de cenario, nao e requisicao; usada para comparacao |
| `calculoscorretos/compras-governamentais/testes/cenario_01_uniao_output_regime_geral.json` | saida esperada (gabarito) de cenario, nao e requisicao; usada para comparacao |
| `calculoscorretos/compras-governamentais/testes/cenario_02_estado_output_observabilidade.json` | saida esperada (gabarito) de cenario, nao e requisicao; usada para comparacao |
| `calculoscorretos/compras-governamentais/testes/cenario_02_estado_output_regime_geral.json` | saida esperada (gabarito) de cenario, nao e requisicao; usada para comparacao |
| `calculoscorretos/compras-governamentais/testes/cenario_03_distrito_federal_output_observabilidade.json` | saida esperada (gabarito) de cenario, nao e requisicao; usada para comparacao |
| `calculoscorretos/compras-governamentais/testes/cenario_03_distrito_federal_output_regime_geral.json` | saida esperada (gabarito) de cenario, nao e requisicao; usada para comparacao |
| `calculoscorretos/compras-governamentais/testes/cenario_04_municipio_output_observabilidade.json` | saida esperada (gabarito) de cenario, nao e requisicao; usada para comparacao |
| `calculoscorretos/compras-governamentais/testes/cenario_04_municipio_output_regime_geral.json` | saida esperada (gabarito) de cenario, nao e requisicao; usada para comparacao |
| `calculoscorretos/compras-governamentais/testes/cenario_05_consorcio_output_observabilidade.json` | saida esperada (gabarito) de cenario, nao e requisicao; usada para comparacao |
| `calculoscorretos/compras-governamentais/testes/cenario_05_consorcio_output_regime_geral.json` | saida esperada (gabarito) de cenario, nao e requisicao; usada para comparacao |
| `calculoscorretos/compras-governamentais/testes/cenario_06_comite_gestor_output_observabilidade.json` | saida esperada (gabarito) de cenario, nao e requisicao; usada para comparacao |
| `calculoscorretos/compras-governamentais/testes/cenario_06_comite_gestor_output_regime_geral.json` | saida esperada (gabarito) de cenario, nao e requisicao; usada para comparacao |
| `calculoscorretos/totais/Teste_totais_1.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `calculoscorretos/varios_itens/Teste_Varios_Itens.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `indicadores/Teste_indicador_gRed_1_presente.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `indicadores/Teste_indicador_gRed_2_ausente.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `indicadores/Teste_indicador_gRed_3_tributacaoRegular.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `indicadores/Teste_indicador_gRed_4_cst515.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `pedagio/entrada.json` | rota /api/calculadora/pedagio fora da lista autorizada nesta rodada (somente regime-geral e observabilidade/regime-geral) |
| `tpdoc/tpdoc_imposto_seletivo_2027.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `tpdoc/tpdoc_imposto_seletivo_superfluo_2026.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `tpdoc/tpdoc_nfcom_200044.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `tpdoc/tpdoc_nfse_200043.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `tpdoc/tpdoc_tributacao_regular.json` | sem rota HTTP no mapa (chama service direto, sem mockMvc) |
| `validacoes/pedagio/Teste_pedagio_validacao_1_NumeroDuplicado.json` | rota /api/calculadora/pedagio fora da lista autorizada nesta rodada (somente regime-geral e observabilidade/regime-geral) |
| `validacoes/pedagio/Teste_pedagio_validacao_2_NumeroZero.json` | rota /api/calculadora/pedagio fora da lista autorizada nesta rodada (somente regime-geral e observabilidade/regime-geral) |
| `validacoes/pedagio/Teste_pedagio_validacao_3_NumeroNegativo.json` | rota /api/calculadora/pedagio fora da lista autorizada nesta rodada (somente regime-geral e observabilidade/regime-geral) |
| `validacoes/pedagio/Teste_pedagio_validacao_4_OrigemUfMunicipioDivergentes.json` | rota /api/calculadora/pedagio fora da lista autorizada nesta rodada (somente regime-geral e observabilidade/regime-geral) |
| `validacoes/pedagio/Teste_pedagio_validacao_5_TrechoUfMunicipioDivergentes.json` | rota /api/calculadora/pedagio fora da lista autorizada nesta rodada (somente regime-geral e observabilidade/regime-geral) |
| `validacoes/pedagio/Teste_pedagio_validacao_6_OrigemMunicipioInvalido.json` | rota /api/calculadora/pedagio fora da lista autorizada nesta rodada (somente regime-geral e observabilidade/regime-geral) |
| `validacoes/pedagio/Teste_pedagio_validacao_7_TrechoMunicipioInvalido.json` | rota /api/calculadora/pedagio fora da lista autorizada nesta rodada (somente regime-geral e observabilidade/regime-geral) |
| `xml/bpe-tm.xml` | arquivo XML (nao JSON); rota /api/calculadora/xml/validate fora da lista autorizada |
| `xml/bpe.xml` | arquivo XML (nao JSON); rota /api/calculadora/xml/validate fora da lista autorizada |
| `xml/cte-simplificado.xml` | arquivo XML (nao JSON); rota /api/calculadora/xml/validate fora da lista autorizada |
| `xml/cte.xml` | arquivo XML (nao JSON); rota /api/calculadora/xml/validate fora da lista autorizada |
| `xml/entrada.json` | rota /api/calculadora/xml/generate fora da lista autorizada nesta rodada |
| `xml/nf3e.xml` | arquivo XML (nao JSON); rota /api/calculadora/xml/validate fora da lista autorizada |
| `xml/nfce.xml` | arquivo XML (nao JSON); rota /api/calculadora/xml/validate fora da lista autorizada |
| `xml/nfe.xml` | arquivo XML (nao JSON); rota /api/calculadora/xml/validate fora da lista autorizada |
