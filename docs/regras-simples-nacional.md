# Motor do Simples Nacional da Calculadora RTC: regras para o porte em Rust

Documento de apoio ao porte do motor do Simples Nacional (projeto Java `simples`, versão 1.0.2, Spring Boot 4.1.2, Java 25, Jackson 3) para Rust (binário estático mínimo). O porte só vale se responder de forma IDÊNTICA ao Java. Este texto registra o comportamento observado no código-fonte e nos testes; nada foi inventado. Onde o material não permite afirmar, está escrito **a confirmar**, com o que falta.

Convenções:

- Caminhos Java abreviados: `S/` = `src/main/java/br/gov/serpro/rtc/`. Exemplo: `S/api/simplesnacional/service/ProcessadorItemSimples.java:220-330`.
- `arquivo:linha` sempre se refere ao número de linha do arquivo Java.
- Valores marcados "carga conforme testes" vêm dos testes e das migrações Flyway do projeto `regular` (`flyway/sql/manutencao/V0047`, `V0049`, `V0050`, `V0051`). O arquivo `calculadora-pro.db` não faz parte do código-fonte recebido; ver seção 13.

---

## 1. Visão geral, rotas e convenções HTTP

### 1.1 Rotas cobertas

| Método | Rota (após o context-path) | Controller | Observação |
|---|---|---|---|
| POST | `/calculadora/observabilidade/simples-nacional` | `SimplesNacionalController` (`S/api/simplesnacional/controller/SimplesNacionalController.java:45-57`) | Endpoint clássico, marcado como depreciado |
| POST | `/calculadora/observabilidade/simples-nacional/nao-assistido` | idem, linhas 59-71 | Endpoint unificado (CRT e NFS-e) |
| GET | `/calculadora/observabilidade/simples-nacional/erros?codigo=VSN-xxx` | idem, linhas 73-79 | Catálogo de erros |
| GET | `/calculadora/simples-nacional/atividades` | `S/api/atividadesimples/controller/AtividadeSimplesController.java` | Lista de atividades |
| GET | `/calculadora/simples-nacional/atividades/{codigo}` | idem | Uma atividade; 404 de corpo vazio se não existe |
| GET | `/versao` | `S/api/versao/controller/VersaoController.java` | Versões do app e da base |

`@RequestMapping("calculadora/observabilidade/simples-nacional")` está em `SimplesNacionalController.java:37`. O endpoint "assistido" NÃO existe neste código-fonte.

Context-path e porta: `application-offline.yml` define `server.port: 8082` (linha 79) e `context-path: /api` (linha 81). O `application.yml` base (perfil de nuvem) NÃO veio no código-fonte, portanto o context-path fora do perfil offline é **a confirmar**. Para o porte, assumir `/api` (perfil offline), configurável.

`/versao/status` só existe no perfil offline (`VersaoOfflineController`) e está fora do escopo; o teste `VersaoControllerTest` confirma 404 em `/versao/status` fora do perfil offline.

### 1.2 Jackson 3 (configuração de serialização)

De `application-offline.yml` (linhas 56-65):

- `use-jackson2-defaults: true`.
- `fail-on-unknown-properties: false`: campos desconhecidos na entrada são IGNORADOS (nunca geram erro).
- `default-property-inclusion: NON_NULL`: campo nulo não é emitido, exceto nos records que declaram `@JsonInclude(ALWAYS)` (ver 3.x).
- `date-format: yyyy-MM-dd'T'HH:mm:ssXXX` (linha 57) para datas/horas. Apenas o `timestamp` do erro 422 usa `Instant`; o formato exato em que o Instant é serializado é **a confirmar** (ver 11.4).

Records de saída usam `@JsonPropertyOrder`: a ordem dos campos no JSON é a ordem declarada em cada record (seção 4).

### 1.3 Respostas

| Situação | HTTP | Corpo |
|---|---|---|
| Cálculo concluído (inclusive com erros por item) | 200 | `ObservabilidadeSimplesDomain` |
| Erros globais de validação (acumulados) | 422 | ProblemDetail com `errors[]` (seção 11) |
| JSON malformado | 400 | ProblemDetail, tipo "Mensagem incompreensível" (seção 11.3) |
| Parâmetro de consulta inválido (GET) | 400 | ProblemDetail (atividades) |
| Exceção genérica não tratada | 500 | ProblemDetail genérico (**a confirmar** o corpo exato) |
| GET erros com código inexistente | 404 | corpo vazio |
| GET atividades/{codigo} inexistente | 404 | corpo vazio |

Cabeçalhos das respostas 200 de sucesso: `X-CALC-APP-VERSION` e `X-CALC-DB-VERSION` (teste `VersaoControllerTest:35-36` confirma a presença em `/versao`; para os POST o código que adiciona o cabeçalho é um filtro/advice compartilhado, valores **a confirmar**; presume-se que respostas 422 não os carreguem, **a confirmar**).

---

## 2. Política numérica (idêntica em todo o motor)

Fonte: `S/shared/util/ArredondamentoUtils.java:63-274`.

- Tipo numérico: `java.math.BigDecimal` com aritmética EXATA (sem MathContext) em soma, subtração e multiplicação. Em Rust usar decimal de precisão arbitrária (por exemplo `bigdecimal` ou inteiro escalado com `i128`/bignum; ver riscos no fim: alíquotas aceitam até 34 casas decimais, e a multiplicação exata pode passar de 60 dígitos).
- `RoundingMode`: `HALF_EVEN` (banker's rounding) em todos os arredondamentos. `MODO = HALF_EVEN`.
- `ESCALA_VALOR_FISCAL = 2` (valores monetários finais: `setScale(2, HALF_EVEN)`).
- `CONTEXTO_DIVISAO = MathContext(34, HALF_EVEN)`: usado apenas em `dividir`, que o motor do Simples NÃO usa.
- `percentualParaFracao(x) = x.movePointLeft(2)` (divisão por 100 exata, sem arredondar).
- Alíquota na SAÍDA (`formatarAliquota`): arredonda para 4 casas (`HALF_EVEN`), aplica `stripTrailingZeros`, e garante no mínimo 2 casas decimais; apresentação final com 2 a 4 casas (ex.: `1.25`, `0.0187`, `2.75`, `4.00`, `1.6839`). Serializador `BigDecimalTDec0302_04Serializer` (saída como string, `toPlainString`).
- Valor monetário na SAÍDA: `BigDecimalTDec1302Serializer`: `setScale(2, HALF_EVEN).toPlainString()` como STRING JSON; lança exceção se negativo.
- `resolucaoAliquotas.itens[].pIBSSN/pCBSSN`: serializador `BigDecimalTextoIntegralSerializer`: `toPlainString()` SEM mudar a escala (texto integral, preserva as casas da resolução; ver 7.4).

Formatos de entrada (todos recebidos como STRING JSON; regexes validadas ANTES de `new BigDecimal`, definidas em `S/api/simplesnacional/service/ProcessadorItemSimples.java:74-94`):

- Valor monetário: `\d{1,13}(\.\d{1,2})?` (até 13 inteiros, até 2 decimais; sem sinal, sem expoente, sem espaços).
- Alíquota: `\d{1,3}(\.\d{1,34})?` (até 3 inteiros e 34 decimais; sem sinal, sem expoente).
- Mensagens de formato (constantes em `ProcessadorItemSimples`):
  - `DESCRICAO_FORMATO_VALOR` = `até 13 dígitos inteiros e até 2 casas decimais, sem notação científica (ex.: 1000.00)`.
  - `DESCRICAO_FORMATO_ALIQUOTA` = `até 3 dígitos inteiros e até 34 casas decimais, sem notação científica (ex.: 1.6839)`.
- `converterNoFormato` (`ProcessadorItemSimples.java:616-631`):
  - valor que começa com sinal negativo: `O valor não pode ser negativo, recebido: '%s'.`
  - fora do formato: `O valor não é um número decimal válido, recebido: '%s'. Informe %s.` (o segundo `%s` é a descrição de formato acima).
  - Ordem: o teste de negativo vem antes do teste do padrão (o teste de integração `entradaForaDoFormato_eErroDeItem_semConverterNotacaoCientifica` confirma que `-2.75` produz VSN-005 com o texto "não pode ser negativo").

Vetores dourados de arredondamento (teste `Teste_SimplesNacionalCalculoService`, integração `SimplesNacionalControllerTest:915-980`):

- 987654.32 × 1.6839379378389463610262954% = 16631.49 (usa TODAS as casas da alíquota na conta; a saída exibe `pCBSSN` = `1.6839`). Com 1.6839 daria 16631.11.
- IBS: 987654.32 × 0.01867380622521988789135487% = 184.43; `pIBSSN` exibido `0.0187`.
- 160.40 × 1.25% = 2.005 → 2.00 (HALF_EVEN); 160.40 × 2.75% = 4.411 → 4.41; `totalItem` = 6.41.
- Base 950.00 + IS 50.00 (quando IS compõe receita... ver 6.1; no carga atual NÃO compõe): vIBS 11.88 (11.875 HALF_EVEN), vCBS 26.12 (26.125).

---

## 3. Contratos de entrada

Todas as entradas são records Java com campos String (inclusive números como `data`, `tpDoc`, `CRT`), exceto onde indicado. Campos ausentes chegam como `null`. Campos desconhecidos são ignorados.

### 3.1 Endpoint clássico: `OperacaoSimplesInput` (`S/api/simplesnacional/model/input/OperacaoSimplesInput.java:26-63`)

| Campo JSON | Tipo | Observação |
|---|---|---|
| `id` | String | obrigatório (VSN-013) |
| `versao` | String | obrigatório (VSN-013) |
| `data` | String | `yyyy-MM-dd`, data do fato gerador (VSN-012) |
| `tpDoc` | String | código do documento (VSN-014/015) |
| `CRT` | String | `@JsonProperty("CRT")` (maiúsculo) |
| `tpRegimeIBSCBS` | String | opcional |
| `tpEnteGov` | String | opcional (VSN-024) |
| `itens` | lista de `ItemSimplesInput` | obrigatório, não vazio (VSN-011) |

`ItemSimplesInput` (`.../ItemSimplesInput.java:25-90`): `numero` (Integer), `cAtivSN`, `cClassTrib`, `nbs` (alias aceito `NBS`), `ncm` (alias aceito `NCM`), `baseCalculo`, `valorImpostoSeletivo`, `pIBSSN`, `pCBSSN` (todos String). `@JsonAlias` significa que, na ENTRADA, `NCM`/`NBS` em maiúsculo também são aceitos (teste `Teste_ItemSimplesJsonAliasTest`).

### 3.2 Endpoint nao-assistido: `OperacaoSimplesNaoAssistidaInput` (`.../OperacaoSimplesNaoAssistidaInput.java:19-75`)

Campos: `id`, `versao`, `data`, `tpDoc`, `CRT`, `tpRegimeIBSCBS`, `opSimpNac`, `regApIBSCBSSN`, `regApTribSN`, `tpEnteGov`, `aliquotasEfetivas` (objeto `AliquotasEfetivasInput`), `itens` (lista de `ItemSimplesUnificadoInput`).

`ItemSimplesUnificadoInput` (`.../ItemSimplesUnificadoInput.java:22-86`): `numero` (Integer), `cAtivSN`, `cClassTrib`, `nbs` (alias `NBS`), `ncm` (alias `NCM`), `baseCalculo`, `valorImpostoSeletivo`, `tribISSQN`, `tpRetISSQN`, `tpBM`.

`AliquotasEfetivasInput` (`.../AliquotasEfetivasInput.java:23-105`):

- `fatorR` (Boolean), `impedimentoSublimite` (Boolean).
- `anexoI`, `anexoII`: `AnexoParUnicoInput` { `pCBSSN`, `pIBSSN` } (String, pontos percentuais).
- `anexoIII`, `anexoIV`, `anexoV`: `AnexoComIssInput` { `pCBSSN`, `pIBSSN`, `semRedistribuicaoISS` { `pCBSSN`, `pIBSSN` } }.

Ordem de leitura: irrelevante para a entrada; a ordem de VALIDAÇÃO está na seção 5.

---

## 4. Contratos de saída (ordem exata dos campos)

Todos os campos listados abaixo, na ordem do `@JsonPropertyOrder`. "NON_NULL" = campo nulo não é emitido. "ALWAYS" = campo nulo é emitido como `null`.

### 4.1 `ObservabilidadeSimplesDomain` (`S/api/simplesnacional/model/output/ObservabilidadeSimplesDomain.java:28-45`), NON_NULL

`oper`, `resolucaoAliquotas`, `objetos`, `total`. O teste do nao-assistido verifica a ordem dos blocos: `oper`, `resolucaoAliquotas`, `objetos`, `total`. No endpoint clássico `resolucaoAliquotas` não é emitido.

### 4.2 `OperacaoSimplesDomain` (`.../OperacaoSimplesDomain.java:21-64`), NON_NULL

Ordem: `data`, `tpDoc`, `CRT`, `tpRegimeIBSCBS`, `opSimpNac`, `regApIBSCBSSN`, `regApTribSN`, `tpEnteGov`, `regimeApuracao`. O endpoint clássico não preenche `opSimpNac`, `regApIBSCBSSN`, `regApTribSN` e `regimeApuracao` quando nulos (NON_NULL os omite). No nao-assistido, `regimeApuracao` é o código do enum `CodigoRegimeApuracaoSimplesEnum` (`SN_PLENO`, `SN_SUBLIMITE`, `PENDENTE`, `PENDENTE_SUBLIMITE`, `SOMENTE_RECEITA`).

### 4.3 `ObjetoSimplesDomain` (`.../ObjetoSimplesDomain.java:27-42`), NON_NULL

Ordem: `nObj`, `estadoItem`, `motivoEstado`, `tribCalc`, `erros`.

- `estadoItem` (`EstadoItemSimplesEnum`): `CALCULADO`, `NAO_CALCULADO`, `NAO_IMPLEMENTADO`, `INCONSISTENCIA_ENTRADA`, `FALHA_TECNICA`.
- `motivoEstado`: `MotivoEstadoSimplesDomain` { `codigo`, `descricao` } (`.../MotivoEstadoSimplesDomain.java:23-44`, ALWAYS).
- `erros`: lista de `ErroDetalhe` (seção 11.2).

### 4.4 `TributosSimplesDomain` (`.../TributosSimplesDomain.java:33-111`), NON_NULL

Ordem: `vRBSNitem`, `tpRBSN`, `tpRBSNDescricao`, `vBC`, `pIBSSN`, `vIBSSN`, `vIBSPendSusp`, `pCBSSN`, `vCBSSN`, `vCBSPendSusp`, `IS` (objeto `{ "valor": "..." }`), `totalItem`, `memoriaCalculo` (objeto `{ "cbs": "...", "ibs": "..." }`).

Para `NAO_CALCULADO`, o `tribCalc` contém SOMENTE `vRBSNitem`, `tpRBSN`, `tpRBSNDescricao` (`SimplesNacionalCalculoService.java:176-186`).

### 4.5 `TotalSimplesDomain` (`.../TotalSimplesDomain.java:43-152`), NON_NULL

Ordem: `vRBSNtot`, `vBC`, `vIBSSNtot`, `vIBSSNtotPendSusp`, `vCBSSNtot`, `vCBSSNtotPendSusp`, `totalIs`, `totalTributos`.

- Cada campo é a SOMA dos valores presentes nos `tribCalc` dos itens; se nenhum item tem aquele valor, o campo é nulo (omitido).
- `totalTributos` = IBS devido + CBS devido + IS, somando os que estiverem presentes (e só quando algum estiver presente; **a confirmar** se pendentes/suspensos entram: pelo `totalItem`, que soma só o devido e o IS, presume-se que NÃO entram, mas a confirmação exige reler `TotalSimplesDomain.java:43-152`).
- Itens `CALCULADO` e `NAO_CALCULADO` com `tribCalc` entram (o `NAO_CALCULADO` contribui apenas `vRBSNitem`).
- Se nenhum item tem `tribCalc`, `total` é nulo (não emitido).
- Teste: itens (160.40, 160.40, 100.01 com 1.25/2.75): `vIBSSNtot` = 5.25 (2.00+2.00+1.25), `vCBSSNtot` = 11.57, `totalTributos` = 16.82. Os totais somam os valores JÁ ARREDONDADOS por item.

### 4.6 `ResolucaoAliquotasNaoAssistidoDomain` (`.../ResolucaoAliquotasNaoAssistidoDomain.java:22-47`), ALWAYS

Ordem: `fatorR`, `indSublimite`, `itens`, `avisos`.

`ResolucaoAliquotaItemDomain` (`.../ResolucaoAliquotaItemDomain.java:44-105`), ALWAYS (nulos emitidos como `null`): `numero`, `cAtivSN`, `anexoAplicado`, `tipoAliquota`, `regraAliquota`, `pIBSSN`, `pCBSSN`, `motivo`, `avisos`.

`resolucaoAliquotas.itens` mantém a ORDEM DE ENTRADA; `objetos` é reordenado por `nObj` (seção 5.9).

`ResolucaoAliquotasAssistidoDomain` não é usado pelos endpoints cobertos.

---

## 5. Ordem de operações

### 5.1 Endpoint clássico: `SimplesNacionalObservabilidadeService.processarOperacao` (`S/api/simplesnacional/service/SimplesNacionalObservabilidadeService.java:93-165`)

1. Validação global (linhas 187-326), acumulando TODOS os erros (não para no primeiro), na ordem:
   - id e versão: VSN-013 (190-197);
   - lista de itens vazia/ausente: VSN-011 (205-208);
   - escopo (229-304);
   - data: VSN-012 (349-362);
   - `tpEnteGov`: VSN-024 (316-326).
   Se houver algum erro global, lança `ErrosCalculoException` (HTTP 422).
2. Busca do regime pela tabela de enquadramento (data do fato gerador); sem linha: erro global VSN-026 com ponteiro `#/CRT` (106-113).
3. Se `tpEnteGov` é 2, 3 ou 4: busca do fator de transição na data; sem linha: VSN-025 (121-130).
4. Contexto: `ContextoItemSimples.classico` (142-143): vocabulário nulo, SEM completar cAtivSN com zero, IS obrigatório, alíquotas com precisão integral.
5. Processamento de cada item em paralelo (threads virtuais), mantendo a ordem de entrada na coleta; alíquotas vêm do próprio item (`validarAliquota`, 175-183).
6. Ordenação de `objetos` por `nObj` (estável, nulos primeiro), montagem dos totais, `oper` e resposta.

Regras de escopo (229-304), em ordem:

- `tpDoc` ausente: VSN-014.
- `tpDoc` não numérico, OU `tpDocSemTratamentoCalculadora`, OU `!tpDocSuportado`: VSN-015 (ponteiro `#/tpDoc`).
- `CRT` fora de 1 a 4: VSN-016 e retorno antecipado do bloco de escopo.
- `tpRegimeIBSCBS` fora de {1,2} (quando informado): VSN-017 e retorno antecipado.
- Incoerência: VSN-018 quando (CRT=4 com qualquer tpRegimeIBSCBS) ou (CRT 1 ou 2 com tpRegimeIBSCBS=2) ou (CRT=3 com tpRegimeIBSCBS=1).
- Fora do escopo: VSN-019 quando CRT=4, ou tpRegimeIBSCBS=1, ou CRT=3 sem tpRegimeIBSCBS.

Testes confirmam: CRT=1 com tpRegime=1 resulta em 422 VSN-019 (`SimplesNacionalControllerTest:747`); CRT=4 VSN-019; CRT 1 com tpRegime 2 VSN-018; CRT 3 sem tpRegime VSN-019; tpDoc 91 não suportado (carga dos testes unitários) VSN-015; tpDoc 77, 94, 95, 96 VSN-015.

### 5.2 Endpoint nao-assistido: `CalculoSimplesUnificadoService.processar` (`S/api/simplesnacional/service/CalculoSimplesUnificadoService.java:137-218`)

1. Validação global (390-426): id, versão, data, `tpEnteGov`, itens.
2. `validarDocumento` (435-463): VSN-014 e VSN-015.
3. `validarRegime` (478-490): resolve o vocabulário (CRT ou NFSE) pela tabela `TIPO_DFE_CALCULO_SIMPLES_NACIONAL`:
   - Vocabulário NFSE: `CRT` e `tpRegimeIBSCBS` são PROIBIDOS (VSN-033).
   - Família CRT: `opSimpNac`, `regApIBSCBSSN` e `regApTribSN` são PROIBIDOS (VSN-033).
4. `validarRegimeCrt` (502-535): VSN-016, 017, 018 (mesmas regras do clássico).
5. `validarRegimeNfse` (542-555) e `validarCampoNfse` (557-574): VSN-030, 031, 032. Optantes são `opSimpNac` 3 e 4 (linha 93). Domínio dos campos: 1 a 3. Obrigatórios com optantes; proibidos com `opSimpNac` 1 ou 2.
6. `validarQuantidadeItens` (466-475): VSN-034, mensagem `O documento %s admite %s, recebidos %d.` onde o segundo `%s` é `exatamente 1 item` ou `no máximo N itens`.
7. Regime pela tabela de enquadramento; sem linha: VSN-019 via `erroForaDoEscopo` (588-613).
8. Fator de transição: VSN-025 (165-174), mesma regra do clássico.
9. `fonte.obter` (obtenção das alíquotas efetivas, `SimplesNacionalNaoAssistidoService.FonteRequisicao.obter`, 67-88) só quando o regime `calculaTributos` (177): `aliquotasEfetivas == null` resulta em VSN-039 com ponteiro `#/aliquotasEfetivas`; formato inválido resulta em erro global VSN-005/007 com caminho completo (ex.: `#/aliquotasEfetivas/anexoIII/semRedistribuicaoISS/pCBSSN`, linhas 125-141). `semRedistribuicaoISS` só é considerado se algum de seus campos foi informado (110-114).
10. Avisos (361-377): regime `geraIbs` igual a `impedimentoSublimite` gera aviso "diverge"; `regApIBSCBSSN=2` com `regApTribSN=1` gera aviso "incoerente". Textos exatos: **a confirmar** (ler `CalculoSimplesUnificadoService.java:361-377`).
11. Resolução de alíquotas por item (234-329): `EscolhaParAliquotasService` (seção 8), VSN-040 (`FATOR_R_AUSENTE`) com ponteiro `#/aliquotasEfetivas/fatorR`; alíquotas exigidas ausentes: VSN-004 (CBS) e VSN-006 (IBS) com ponteiro dentro de `aliquotasEfetivas`, via `exigir` (301-316).
12. Processamento comum de item (`ProcessadorItemSimples`, seção 5.3), cálculo (seção 6), totais, `oper` (inclui `regimeApuracao`), `resolucaoAliquotas`.

### 5.3 Pipeline por item: `ProcessadorItemSimples.processarItem` (`S/api/simplesnacional/service/ProcessadorItemSimples.java:220-330`)

Em ordem (cada passo acumula erros no `ItemCollectorSimples`, exceto onde indicado "retorno antecipado"):

1. (a) `numero` nulo: VSN-010 (225-228).
2. (b) `cClassTrib` sem tratamento implementado (`contarTratamentosNaoImplementados` > 0, 402-418): retorno antecipado com estado `NAO_IMPLEMENTADO`, erro VSN-027, sem `tribCalc` (235-238). Este estado é sobrescrito de forma incondicional por `addNaoImplementado`.
3. (c) NCM igual a `00` ou `00000000` vira nulo, se o contexto permite (`permiteNcmZero`) (242-243).
4. (d) `baseCalculo`: ausente VSN-001; inválida ou negativa VSN-002 (248-249).
5. (e) `validarEstrutural` de nomenclatura (253; ver seção 9).
6. (f) `valorImpostoSeletivo` (vIS):
   - clássico e documentos da família CRT: `validarDecimal` com VSN-003 (ausente ou inválido);
   - documentos sem IS (NFS-e): `validarImpostoSeletivoNaoAdmitido` (591-603): ausente ou zero é aceito; valor diferente de zero resulta em VSN-035; o resultado é SEMPRE nulo.
7. (g) `resolverTipoReceitaBruta` (445-483): VSN-020, VSN-021 (texto: `O cClassTrib '%s' não existe ou não está vigente na data '%s': o tpRBSN não pôde ser determinado.`), VSN-022, VSN-026.
8. (h) `validarPorClassificacao` de nomenclatura (270; seção 9).
9. (i) Se o regime calcula tributos: `validarCAtivSN` (514-540) e o resolvedor de alíquotas. `cAtivSN` inválido NÃO é erro de entrada (gera motivo de não cálculo); VSN-023 surge quando a atividade é não tributável e o tpRBSN a veda.
10. (j) Se houver erros acumulados: estado `INCONSISTENCIA_ENTRADA`, sem `tribCalc`. Transição do coletor: `CALCULADO` passa a `INCONSISTENCIA_ENTRADA` ao primeiro erro.
11. (k) Senão: `calcularItem` (seção 6). Qualquer exceção resulta em `FALHA_TECNICA`, VSN-999, ponteiro `#/itens/N`, `detail = ex.getMessage()` (323-329).

`nObj` de um item com erro: `nObj != null ? nObj : index + 1` (índice base 0 mais 1). Ponteiros de erro de item: `#/itens/{index}/{campo}`.

Precedência do motivo de não cálculo (`motivoNaoCalculo`, 344-362): `CATIVSN_AUSENTE`, `CATIVSN_DESCONHECIDO`, `CATIVSN_INADMISSIVEL_NO_DOCUMENTO` (usa `siglaDfe` ou o texto "informado", e o `tpDoc`), `ANEXO_SEM_ALIQUOTA_CBS`. Textos em `MotivoNaoCalculoSimplesEnum` (linhas 38-62; **a confirmar** reproduzir literalmente).

Normalização de `cAtivSN` (`normalizarCAtivSN`, 370-376): `trim`; se `completarZero` e o código tem um único dígito, antepõe `"0"`. No clássico: só `trim` (sem completar). No nao-assistido: completa com zero. Isto afeta a localização da atividade.

`validarAliquota` (553-564): alíquota ausente é erro SOMENTE se exigida (`exigeAliquota` do tpRBSN e item com `cAtivSN` válido e regime que gera o tributo). Erros: VSN-004/006 (ausente CBS/IBS), VSN-005/007 (formato inválido CBS/IBS).

### 5.4 Ordenação final (5.9)

Cada item é processado em paralelo; a coleta preserva a ordem de entrada. Depois, `objetos` é ordenado por `nObj` (ordenação ESTÁVEL, nulos primeiro). `resolucaoAliquotas.itens` fica em ordem de entrada.

---

## 6. Cálculo por item

Fonte: `S/api/simplesnacional/service/SimplesNacionalCalculoService.java`, `calcularItem` nas linhas 151-247.

### 6.1 Passos

1. `vRBSNitem` (163-168): se o tpRBSN `compoeReceita`, `round2(soma(baseCalculo [+ vIS se impostoSeletivoCompoeReceita]))`; senão `0`. Na carga atual `impostoSeletivoCompoeReceita = false` em todas as linhas, logo o vIS não entra.
2. Motivo de não cálculo (176-186): regime com `calculaTributos == false` resulta em `REGIME_SOMENTE_RECEITA`; senão usa o `motivoNaoCalculo` do insumo. Havendo motivo: estado `NAO_CALCULADO`, `tribCalc` apenas com `vRBSNitem`, `tpRBSN`, `tpRBSNDescricao`.
3. Alíquotas efetivas: pipeline em sequência
   - `aplicarRedutorCompraGovernamental` (300-302): identidade (não altera);
   - `aplicarDeslocamentoCbsIbs` (333-357);
   - `arredondarAliquotasDoLeiaute` (370-376): NFS-e (casas = 2) arredonda cada alíquota para 2 casas `HALF_EVEN` APÓS a transformação; documentos sem limite de casas (casas nulo) mantêm a precisão integral.
4. `vBC = round2(vRBSNitem × fatorReceita)` (204-205).
5. `valorTributo` (387-394): `vRBSNitem × fatorReceita × (alíquota / 100)` exato (usa `movePointLeft(2)`); retorna 0 se a alíquota é nula ou o fator é zero. Depois `round2` por tributo (208-211): `vIBS` e `vCBS` são arredondados separadamente.
6. `repartirPorRegime` (405-413): o destino é `destinoPendenteSuspenso` do regime se o tpRBSN é pendente/suspenso, senão `destinoDevido`. `DEVIDO` entrega (valor, 0); `PENDENTE_SUSPENSO` entrega (0, valor); `ZERO` entrega (0, 0). Resultado vira `vXXXSN` (devido) e `vXXXPendSusp`.
7. IBS só é gerado se `regime.geraIbs`; `pIBSSN` também só é exibido quando `geraIbs` (CRT=2, excesso de sublimite, suprime todo o bloco de IBS).
8. `totalItem` (226-227) = soma do devido (IBS e CBS) + vIS; sem novo arredondamento.
9. `IS`: `ImpostoSeletivoSimplesDomain(valorIs)` quando `valorIs != null`; `valorIs` é o vIS validado (2 casas na saída).

### 6.2 Compra governamental (`aplicarDeslocamentoCbsIbs`, 333-357)

- `tpEnteGov == null`, ou ambas as alíquotas nulas: sem alteração.
- União (`tpEnteGov = 1`): `pCBS' = pCBS + pIBS`, `pIBS' = 0` (alíquota nula tratada como zero).
- 2, 3 ou 4 (estados, DF, municípios): `pIBS' = pIBS + f × pCBS`, `pCBS' = (1 − f) × pCBS`, onde `f` é o fator de transição vigente na data (tabela `TRANSICAO_ALIQUOTA_COMPRA_GOV_SIMPLES_NACIONAL`, seção 10.4). Se `f` for nulo, `Objects.requireNonNull` lança exceção, capturada e transformada em `FALHA_TECNICA` com VSN-999.
- Vetores: União com pIBS 1.25 e pCBS 2.75 resulta em pCBS 4.00, vCBS 40.00 sobre base 1000; Estado com f = 0.10 resulta em pIBS 1.525 e pCBS 2.475.
- NFS-e (2 casas): 2.2154 vira 2.22 e 0.0257 vira 0.03; base 10000: vCBS 222.00, vIBS 3.00, totalItem 225.00. NFS-e com União: 2.2154 + 0.0257 = 2.2411 vira 2.24; vCBS 224.00.

### 6.3 `memoriaCalculo` (249-268)

Texto produzido com `String.format`:

`Receita bruta do Simples Nacional de R$ %s (%s). A base de cálculo utilizada é de R$ %s, com alíquota efetiva de %s%%. Valor devido de R$ %s e pendente/suspenso de R$ %s.`

- Money: `DecimalFormat("#,##0.00")` com símbolos pt-BR (milhar `.`, decimal `,`), `HALF_EVEN`.
- Percentual: `DecimalFormat("#,##0.00##")` pt-BR, `HALF_EVEN`, aplicado à alíquota EXATA (já pós-transformação e arredondamento do leiaute).
- A ordem dos argumentos (receita, descrição do tpRBSN, base, alíquota, devido, pendente/suspenso) deve ser conferida em `SimplesNacionalCalculoService.java:249-268` no porte (**a confirmar**: atribuição exata dos três primeiros `%s`; o texto acima é o formato).
- `memoriaCalculo.ibs` é nulo (omitido) quando o IBS não é gerado.

### 6.4 Vetores dourados (`Teste_SimplesNacionalCalculoService`)

| Caso | Entrada | Saída |
|---|---|---|
| Interna | base 1000.00, pIBS 1.25, pCBS 2.75, tpRBSN 1, CRT 1 | vIBS 12.50, vCBS 27.50, totalItem 40.00 |
| IS | base 950 + vIS 50 (esperado 11.88 e 26.12) | vIBS 11.88 (11.875), vCBS 26.12 (26.125), IS 50.00, totalItem 88.00 |
| tpRBSN 5 | fator 0.5 | vBC 500.00, vIBS 6.25, vCBS 13.75 |
| tpRBSN 4, CRT 1 | pendente/suspenso | vIBSPendSusp 12.50, vCBSPendSusp 27.50, totalItem 0.00 |
| CRT 3 + tpRegime 2, tpRBSN 4 | destino ZERO | tudo 0 |
| União | pIBS 1.25, pCBS 2.75 | pCBS 4.00, vCBS 40.00 |
| Estado, f = 0.10 | pIBS 1.25, pCBS 2.75 | pIBS 1.525, pCBS 2.475 |

Observação: o caso "IS" mostra vBC/valores que implicam que o vIS compõe a base em um caso de teste de unidade; na carga oficial `impostoSeletivoCompoeReceita` é falso. Para o porte, tratar a flag como PARÂMETRO lido da tabela `TIPO_RECEITA_BRUTA_SIMPLES_NACIONAL.TRBS_IN_IS_COMPOE_RECEITA`, e reproduzir ambos os ramos.

---

## 7. Resolução de alíquotas no nao-assistido

### 7.1 Escolha do par: `EscolhaParAliquotasService.escolher` (`S/api/simplesnacional/service/EscolhaParAliquotasService.java:235-308`)

Regras, em ordem:

1. DOCUMENTO: atividade inadmissível no documento: sem par (`ATIVIDADE_INADMISSIVEL_NO_DOCUMENTO`).
2. ATIVIDADE_NAO_TRIBUTADA: atividade sem anexos (código 90): `ParAliquotasSimples.ZERO` (0/0), `SEM_ALIQUOTA`.
3. Escolha do anexo: se `anexoComFatorR != null` e `fatorR == null`, resulta em `FATOR_R_AUSENTE`; senão `anexo = fatorR ? anexoComFatorR : anexoSemFatorR`.
4. ANEXO_SEM_ISS: anexos I e II usam o par único (`PAR_UNICO`).
5. Anexos III a V:
   - `impedimentoSublimite` resulta em `ISS_FORA_DO_SIMPLES` (`SEM_REDISTRIBUICAO`);
   - senão, uma situação cadastrada de regra `ISS_FORA_DO_SIMPLES` que case com os campos informados;
   - senão, `!issNoSimples` da atividade resulta em `ATIVIDADE_SEM_ISS`;
   - senão, avaliam-se, nesta ordem, `ISS_NAO_INCIDE`, `ISENCAO_MUNICIPAL`, `ISS_RETIDO`;
   - senão, `PADRAO` (`COM_REDISTRIBUICAO`).
6. Se `SEM_REDISTRIBUICAO` e o par "sem" é nulo, usa-se o par "com" com o aviso `Par sem redistribuição do ISS ausente no anexo %s; aplicado o par com redistribuição, igual quando o ISS não passa do teto.`

`motivo` (316-322): `RESOLVIDA` versus `ANEXO_SEM_ALIQUOTA` conforme `par == null || pCBSSN == null`.

Enum `MotivoResolucaoAliquota`: `RESOLVIDA`, `ATIVIDADE_SEM_ANEXO`, `ATIVIDADE_DESCONHECIDA`, `ANEXO_SEM_ALIQUOTA`, `ATIVIDADE_INADMISSIVEL_NO_DOCUMENTO`, `FATOR_R_AUSENTE`, `ITEM_NAO_IMPLEMENTADO`.

### 7.2 Campos de ISS: `avaliarCamposIss` (`EscolhaParAliquotasService.java:139-217`)

Erros VSN-036, 037, 038; avisos E0580, E0536, E0594. Na família CRT os três campos de ISS (`tribISSQN`, `tpRetISSQN`, `tpBM`) são IGNORADOS com aviso. Textos de aviso e códigos exatos: **a confirmar** (ler 139-217).

`inteiro()` (339-348): `trim` + parse inteiro tolerante; resultado nulo se inválido.

Situações de ISS (tabela `SITUACAO_ISS_PAR_ALIQUOTA_SIMPLES_NACIONAL`, carga conforme testes, 10 linhas): `ISS_FORA_DO_SIMPLES` via CRT=2, regApIBSCBSSN=2, regApTribSN=2 ou 3; `ISS_NAO_INCIDE` via tribISSQN 2, 3, 4; `ISENCAO_MUNICIPAL` via tpBM=1; `ISS_RETIDO` via tpRetISSQN 2, 3. Todas `SEM_REDISTRIBUICAO`; `ordem` = ordinal da regra + 1.

### 7.3 Fonte das alíquotas (`SimplesNacionalNaoAssistidoService`)

`montarResolucao` (91-94). As alíquotas informadas em `aliquotasEfetivas` são strings em pontos percentuais e entram no cálculo com TODA a precisão (até 34 casas).

### 7.4 Serialização da resolução

`resolucaoAliquotas.itens[].pIBSSN/pCBSSN`: `toPlainString` sem mudança de escala (seção 2). `ALWAYS` nos itens (nulos viram `null`).

---

## 8. Documentos, regimes e vocabulários

### 8.1 Tabela de efeitos do tpRBSN (`TIPO_RECEITA_BRUTA_SIMPLES_NACIONAL`)

Fonte: migração `V0050` (carga real da migração; as colunas e linhas abaixo são do `INSERT`) e `V0047`. Todas com vigência de `2027-01-01` sem fim.

| tpRBSN | descrição | compõe receita | IS compõe | fator | pend/susp | exige alíquota | vedado em não tributável |
|---|---|---|---|---|---|---|---|
| 0 | Não é receita bruta | 0 | 0 | 0.0 | 0 | 0 | 0 |
| 1 | Receita bruta - interna | 1 | 0 | 1.0 | 0 | 1 | 1 |
| 2 | Receita bruta - interna sem cálculo de IBS e CBS | 1 | 0 | 0.0 | 0 | 0 | 1 |
| 3 | Receita bruta - exportação direta | 1 | 0 | 0.0 | 0 | 0 | 1 |
| 4 | Receita bruta - exportação indireta | 1 | 0 | 1.0 | 1 | 1 | 1 |
| 5 | Receita bruta - mercado interno e exportação | 1 | 0 | 0.5 | 0 | 1 | 1 |
| 9 | Fornecimento incompatível com SN | 1 | 0 | 0.0 | 0 | 0 | 0 |

Linhas específicas do vocabulário NFS-e (conforme testes; migração não disponível): somente tpRBSN 1 tem fator 1 e exige alíquota; os demais têm fator 0, sem pend/susp e `exigeAliquota` falso. A pesquisa prefere a linha do vocabulário informado sobre a linha padrão (vocabulário nulo): `ORDER BY CASE WHEN vocab IS NULL THEN 1 ELSE 0 END, inicioVigencia DESC`. **a confirmar** contra o `.db`.

Código tpRBSN presente na classificação sem linha vigente nesta tabela na data: erro de item VSN-026.

### 8.2 Regimes (`REGIME_APURACAO_SIMPLES_NACIONAL`, migração V0050)

| código | calculaTributos | geraIbs | destinoDevido | destinoPendenteSuspenso |
|---|---|---|---|---|
| SN_PLENO | sim | sim | DEVIDO | PENDENTE_SUSPENSO |
| SN_SUBLIMITE | sim | não | DEVIDO | PENDENTE_SUSPENSO |
| PENDENTE | sim | sim | PENDENTE_SUSPENSO | ZERO |
| PENDENTE_SUBLIMITE | sim | não | PENDENTE_SUSPENSO | ZERO |
| SOMENTE_RECEITA | não | (nulo) | (nulo) | (nulo) |

A migração V0050 só carrega 3 linhas de `REGIME_APURACAO_SIMPLES_NACIONAL` nas colunas `RASN_CRT`/`RASN_TPREGIMEIBSCBS`: (1,nulo) Simples Nacional, (2,nulo) excesso de sublimite com `geraIbs=0`, (3,2) pendente com destino `PENDENTE_SUSPENSO`/`ZERO`. A tabela completa dos cinco códigos (com `SOMENTE_RECEITA`, regimes NFS-e) vem dos testes `ParametrizacaoSimplesNacionalTest`; **a confirmar** contra o `.db`.

### 8.3 Enquadramento (`ENQUADRAMENTO_REGIME_SIMPLES_NACIONAL`, carga conforme testes)

Chave de busca: (vocabulário, campos do enquadramento, data). Parâmetro nulo casa apenas com coluna nula. Ordenação: `ORDER BY e.inicioVigencia DESC, r.inicioVigencia DESC`; vale a primeira linha.

- Vocabulário CRT: (CRT 1, tpRegime nulo) SN_PLENO; (2, nulo) SN_SUBLIMITE; (1,1) e (2,1) SOMENTE_RECEITA; (3,2) PENDENTE.
- Vocabulário NFSE (`opSimpNac`, `regApIBSCBSSN`): (3,1) SN_PLENO; (3,2) SN_SUBLIMITE; (3,3) SOMENTE_RECEITA; (4,1) PENDENTE; (4,2) PENDENTE_SUBLIMITE; (4,3) SOMENTE_RECEITA.
- Sem linha (VSN-019 / VSN-026): CRT 3 sem tpRegime, CRT 4, `opSimpNac` 1 ou 2.
- Observação: a regra do endpoint clássico "(1,1) e (2,1) SOMENTE_RECEITA" colide com o escopo (tpRegime=1 é VSN-019, 5.1); no clássico esse caminho não é alcançado. **a confirmar** como o nao-assistido trata CRT=1 com tpRegime=1.

### 8.4 Documentos suportados (`TIPO_DFE_CALCULO_SIMPLES_NACIONAL`)

Migrações: V0050 carrega os tipos de documento 2 (NF-e, tpDoc 55), 3 (NFC-e, 65) e 10 (NFS-e, 91); V0051 acrescenta 4 (CT-e, 57), 5 (CT-e OS, 67), 6 (BP-e, 63), 8 (BP-e TM, 93), 12 (NFCom, 62), todos com vigência desde `2027-01-01`.

Propriedades por documento (casas decimais de alíquota, máximo de itens, admite IS, vocabulário), conforme testes: tpDoc 55, 65, 57, 67, 63, 93 e 62 usam vocabulário CRT, casas nulas, máximo de itens nulo, IS admitido. tpDoc 91 (NFS-e) usa vocabulário NFSE, casas = 2, máximo de 1 item, IS não admitido. tpDoc 97 e 83 existem mas não são suportados. tpDoc 77, 94, 95 e 96 não têm tratamento (VSN-015). **a confirmar** contra o `.db`: as colunas de casas/máximo/IS/vocabulário não aparecem nas migrações lidas.

### 8.5 Fator de transição (`TRANSICAO_ALIQUOTA_COMPRA_GOV_SIMPLES_NACIONAL`, migração V0050)

| Vigência | Fator |
|---|---|
| 2027-01-01 a 2028-12-31 | 0.00 |
| 2029-01-01 a 2029-12-31 | 0.10 |
| 2030-01-01 a 2030-12-31 | 0.20 |
| 2031-01-01 a 2031-12-31 | 0.30 |
| 2032-01-01 a 2032-12-31 | 0.40 |
| 2033-01-01 sem fim | 1.00 |

Antes de 2027-01-01 não há linha: VSN-025. A União NÃO usa esta tabela.

### 8.6 Atividades (`ATIVIDADE_SIMPLES_NACIONAL`, migração V0049, 15 linhas)

| código | ordem | anexo sem fator R | anexo com fator R | não tributável |
|---|---|---|---|---|
| 01 | 1 | I | (nulo) | não |
| 02 | 2 | I | (nulo) | não |
| 03 | 3 | II | (nulo) | não |
| 04 | 4 | II | (nulo) | não |
| 05 | 5 | III | (nulo) | não |
| 06 | 6 | III | (nulo) | não |
| 07 | 7 | III | (nulo) | não |
| 08 | 8 | III | (nulo) | não |
| 09 | 9 | III | V | não |
| 10 | 10 | III | (nulo) | não |
| 11 | 11 | III | (nulo) | não |
| 12 | 12 | III | (nulo) | não |
| 13 | 13 | IV | (nulo) | não |
| 14 | 14 | IV | (nulo) | não |
| 90 | 15 | (nulo) | (nulo) | sim |

Atenção: no `INSERT` da migração, a coluna "anexo sem fator R" da atividade 09 é `III` e a "com fator R" é `V`. Isto contradiz o comentário da mesma migração ("Anexo III sem o fator, Anexo V com ele") apenas na formulação: a leitura do `INSERT` é a normativa, e o teste do endpoint diz "Fator r >= 28% => Anexo III (anexoComFatorR); fator r < 28% => Anexo V". **a confirmar**: qual coluna o código usa quando `fatorR=true`: em `escolher` (item 3 da seção 7.1) o código usa `anexoComFatorR` quando `fatorR` é verdadeiro. Como a coluna `anexoComFatorR` da atividade 09 vale `V` no `INSERT` e a regra de negócio (fator R maior ou igual a 28%) leva ao Anexo III, existe um possível cruzamento a verificar contra o `.db` e o repositório (`AtividadeSimplesRepository` / mapeamento colunas-record). Não assumir; reproduzir testes `deveExporAtividade9SujeitaAFatorR`.

Rótulos (`ATSN_ROTULO`, `ATSN_ROTULO_CURTO`): dos `INSERT`; por exemplo 02: rótulo `I, menos ICMS`, curto `I`; 05: `III, menos ISS, mais ICMS do I`; 09: `III ou V`; 90: `Não tributável`. Descrições completas estão em `V0049__catalogo_oficial_atividades_simples_nacional.sql`. `issNoSimples` verdadeiro para 07, 09, 10, 12, 13, 14 e `admiteBeneficioMunicipal` verdadeiro para 12 e 13 (conforme testes; colunas não aparecem na migração V0049 lida; **a confirmar** contra o `.db`).

Vínculos atividade x documento (`TIPO_DFE_ATIVIDADE_SIMPLES_NACIONAL`, migrações V0050 e V0051): 01 a 04: NF-e (55) e NFC-e (65); 07 a 14: NFS-e (91); 05: CT-e (57), CT-e OS (67), BP-e (63), BP-e TM (93); 06: NFCom (62); 90: 55, 65, 91, 57, 67, 63, 93, 62. Total de 29 vínculos.

---

## 9. Validação de nomenclatura (NCM e NBS)

Adaptador: `S/api/simplesnacional/adapter/ValidacaoNomenclaturaAdapter.java`.

- `validarEstrutural` (123-143):
  - NCM e NBS informados simultaneamente: VSN-041 (campo `ncm`);
  - formato diferente de `[0-9]{8}` (NCM) ou `[0-9]{9}` (NBS): VSN-051;
  - NCM inexistente na base: VSN-049; NBS inexistente: VSN-050.
- `validarPorClassificacao` (51-67): só roda se a estrutura é válida, não há erros acumulados e a classificação não é nula; usa `ModoValidacaoNomenclatura.PERMISSIVO`. Resultado do `ValidacaoNomenclaturaService`: enum `SEM`, `NCM`, `NBS`, `MISTO`, `EXCECAO_NCM`, `EXCECAO_NBS`; classificação especial `200038`; `TRIO_RIGIDO` = NFE, NFCE, NFSE; regra de aplicabilidade: rejeita quando `!A` ou `(E && !S)`.
- Tradução de exceções para códigos (77-117): VSN-041 a 051. Exceções fora da lista (como `ClassificacaoTributariaNaoEncontrada` e `SiglaDFeNaoEncontrada`) viram VSN-999.
- Textos de exceção do domínio (`NomenclaturaService`/`ValidacaoNomenclaturaService`) devem ser copiados literalmente do Java no porte (**a confirmar** a lista completa; não reproduzida aqui).

---

## 10. Dados de apoio e SQL

Banco: SQLite somente leitura (ADR001). URL: `jdbc:sqlite:file:./calculadora/db/${application.db.filename}?mode=ro&date_class=TEXT&date_string_format=yyyy-MM-dd`. Arquivo `calculadora-pro.db` (nome em `application-offline.yml:12`). O `.db` é gerado pelas migrações Flyway do projeto `regular` (`flyway/sql`, 58 migrações de manutenção e uma de criação `B0001`). Datas são TEXT `yyyy-MM-dd`.

Regra de vigência (todas as consultas): `:data BETWEEN inicio AND COALESCE(fim, :data)`, com `:data` igual à data do fato gerador do documento, NUNCA a data corrente. Quando houver mais de uma linha, vale a primeira, a de maior `inicioVigencia`.

Tabelas usadas pelo motor do Simples: `CLASSIFICACAO_TRIBUTARIA` (`CLTR_TPRBSN`, restrita ao tributo CBS via `TRIBUTO_SITUACAO_TRIBUTARIA.TRST_TBTO_ID = 2`), `TIPO_DFE`, `TIPO_DFE_CLASSIFICACAO`, `TIPO_DFE_ATIVIDADE_SIMPLES_NACIONAL`, `TIPO_DFE_CALCULO_SIMPLES_NACIONAL`, `TIPO_RECEITA_BRUTA_SIMPLES_NACIONAL`, `REGIME_APURACAO_SIMPLES_NACIONAL`, `ENQUADRAMENTO_REGIME_SIMPLES_NACIONAL`, `TRANSICAO_ALIQUOTA_COMPRA_GOV_SIMPLES_NACIONAL`, `SITUACAO_ISS_PAR_ALIQUOTA_SIMPLES_NACIONAL`, `ATIVIDADE_SIMPLES_NACIONAL`, `VERSAO_BASE_DADO`, `NCM`, `NBS`, `NCM_APLICAVEL`, `NBS_APLICAVEL`, `EXCECAO_*`, `TRATAMENTO_CLASSIFICACAO`, `TRATAMENTO_TRIBUTARIO` (coluna `TRTR_IN_POSSUI_AJUSTE`). As consultas SQL exatas estão nos repositórios `S/api/simplesnacional/repository/*`, `S/domain/repository/*` e `S/api/atividadesimples/repository/AtividadeSimplesRepository.java:34-93`. O porte deve copiá-las literalmente (não reproduzidas aqui).

Itens de `cClassTrib` sem tratamento implementado (resultam em `NAO_IMPLEMENTADO`/VSN-027), conforme os testes: 550023, 620001, 620002, 620006, 620007, 800001, 800002, 810001, 811001, 811003, 830001, 221002, 221004. A fonte real é `contarTratamentosNaoImplementados` (402-418) sobre `TRATAMENTO_CLASSIFICACAO`/`TRATAMENTO_TRIBUTARIO` (`TRTR_IN_POSSUI_AJUSTE`): lista **a confirmar** contra o `.db`.

A coluna `CLTR_TPRBSN` é carregada na migração V0050 (164 códigos cClassTrib, planilha de 2026-06-22). Os 34 códigos com tpRBSN = 0 estão listados no comentário da migração: 200019, 410001, 410002, 410003, 410017, 410022, 410026, 410029, 410030, 410032, 410036, 410037, 410999, 550002, 550003, 550006, 550007, 550008, 550009, 550010, 550019, 550020, 620007, 800001, 800002, 810001, 811001, 811002, 811003, 820005, 820006, 820008, 820009, 830001. Os demais tpRBSN (1, 2, 3, 4, 5, 9) vêm dos `UPDATE` da migração, que não foram transcritos aqui. Migrações posteriores (V0052 a V0059) alteram classificações, vigências e alíquotas: o porte deve ler o `.db` final, não as migrações isoladas.

---

## 11. Erros

### 11.1 Códigos (`CodigoValidacaoSimples`, `S/api/simplesnacional/exceptionhandler/enumeration/CodigoValidacaoSimples.java:35-215`)

Catálogo VSN-001..007, 010..051, 000 (`DESCONHECIDO`) e 999 (`FALHA_TECNICA`). VSN-008 e VSN-009 estão aposentados (GET erros devolve 404 para eles; teste `deveRetornar404ParaCodigoDeErroDesconhecido`). Cada código tem `titulo` e `descricao`; `fromCodigo` está na linha 231. Os textos de título/descrição devem ser copiados do arquivo (**a confirmar**; não reproduzidos integralmente aqui). Exemplos confirmados nos testes: VSN-027 título `cClassTrib sem tratamento implementado no cálculo do Simples Nacional`; VSN-026 título começa com `Parametrização do cálculo do Simples Nacional indisponível para a data`.

Uso resumido (códigos observados nas regras acima): 001 base ausente; 002 base inválida; 003 vIS inválido; 004/006 alíquota CBS/IBS ausente; 005/007 alíquota CBS/IBS fora do formato; 010 numero ausente; 011 itens ausentes; 012 data inválida; 013 id/versão ausente; 014 tpDoc ausente; 015 tpDoc inválido/sem tratamento/não suportado; 016 CRT inválido; 017 tpRegimeIBSCBS inválido; 018 combinação incoerente; 019 fora do escopo; 020, 021, 022 (tpRBSN, classificação); 023 atividade não tributável vedada; 024 tpEnteGov inválido; 025 sem fator de transição vigente; 026 parametrização indisponível; 027 cClassTrib sem tratamento implementado; 030 a 032 campos NFS-e; 033 campo proibido no vocabulário; 034 quantidade de itens; 035 vIS não admitido; 036 a 038 campos de ISS; 039 `aliquotasEfetivas` ausente; 040 fator R ausente; 041 a 051 nomenclatura; 999 falha técnica.

### 11.2 `ErroDetalhe` (`S/shared/exceptionhandler/dto/ErroDetalhe.java:27`), NON_NULL

Campos, nesta ordem: `type`, `title`, `code`, `pointer`, `detail`.

- `type` = `{scheme}://{host}/calculadora/observabilidade/simples-nacional/erros?codigo=VSN-xxx` (`ErroGlobalSimples.de`, 21-25; `HttpUtils.getBaseURL` = `scheme://host`, SEM porta e SEM context-path, `HttpUtils.java:19-25`).
- `title` = título do código no catálogo; `code` = `VSN-xxx`.
- `pointer` = `#/campo` (RFC 6901); para itens `#/itens/{index}/{campo}`.
- `detail`: mensagem específica do erro.

### 11.3 HTTP 422 (`ErrosCalculoException`, `S/shared/exceptionhandler/ErrosCalculoException.java:19-33`; `ApiExceptionHandler.java:50-196`)

ProblemDetail com:

- `type`: `about:blank`;
- `title`: `Erros no processamento do cálculo do Simples Nacional`;
- `status`: 422 (presença no corpo **a confirmar**; ProblemDetail padrão do Spring emite `status`; os testes de atividades verificam `$.status` = 400 em respostas 400, então para o 422 presume-se o mesmo);
- `detail`: `O cálculo contém %d erro(s).`;
- `timestamp` (Instant) e `errors` (lista de `ErroDetalhe`) como propriedades extras.

A ORDEM relativa de `type`, `title`, `status`, `detail`, `timestamp`, `errors` no JSON é **a confirmar** (depende do Jackson 3 com `use-jackson2-defaults` e do `ProblemDetail` do Spring Framework 7; o código-fonte não define `@JsonPropertyOrder` para ProblemDetail).

JSON malformado: 400, ProblemType "Mensagem incompreensível" (`{base}/errors/mensagem-incompreensivel`), `ProblemType` em `S/shared/exceptionhandler/enumeration/ProblemType.java`. Também são 400: type mismatch de parâmetro, parâmetro obrigatório ausente, campos inválidos. Exceção genérica: 500 (corpo **a confirmar**).

### 11.4 Erros por item

Erros por item NÃO geram 422: voltam em HTTP 200 dentro de `objetos[].erros` (itens `INCONSISTENCIA_ENTRADA`, `NAO_IMPLEMENTADO`, `FALHA_TECNICA`), com a mesma estrutura de `ErroDetalhe`.

### 11.5 GET erros (`SimplesNacionalErroService.buscarPorCodigo`, 22-28)

`GET .../erros?codigo=VSN-027`: 200 com `{ "codigo", "titulo", "descricao" }` (record `ErroDescricaoSimples(codigo, titulo, descricao)`); código desconhecido ou aposentado: 404 sem corpo. Parâmetro `codigo` ausente: 400 (parâmetro obrigatório, **a confirmar** o corpo).

---

## 12. Endpoints de atividades e versão

### 12.1 `GET /calculadora/simples-nacional/atividades` (`AtividadeSimplesController`)

Parâmetros de consulta:

- `data` (obrigatório, ISO `yyyy-MM-dd`); ausente ou mal formada: 400.
- `anexos` (opcional): lista (CSV ou parâmetro repetido). `converterAnexos` (131-150): `null` = sem filtro; lista vazia = nenhum anexo configurado; valor fora do domínio, ou em minúsculo, gera 400 via `ResponseStatusException` com a mensagem `Anexo inválido: '...'. Valores aceitos: I, II, III, IV, V.` (testes `deveRetornar400ComAnexoForaDoDominio` e `deveRetornar400ComAnexoMinusculo`).
- `tpDoc` (opcional): `validarTpDoc` (`AtividadeSimplesService`, 157-176): não numérico resulta em 400 (o `detail` contém o valor informado); numérico que não existe em `TIPO_DFE` resulta em 400.
- `cClassTrib` (opcional): inexistente ou fora de vigência na data: 400 (o `detail` contém o código; testes `deveRetornar400ParaCClassTribInexistente` e `...ForaDeVigenciaNaData`).

Resposta: lista JSON de `AtividadeSimplesDomain` (`.../AtividadeSimplesDomain.java:80-197`), vazia se a data é anterior à vigência (2027-01-01; teste `deveListarVazioParaDataAnteriorATodaVigencia`). Ordem das propriedades: `codigo`, `ordem`, `descricao`, `anexoSemFatorR`, `anexoComFatorR`, `sujeitaFatorR`, `rotuloAnexo`, `rotuloCurtoAnexo`, `disponivel`, `anexosFaltantes`, `modoFatorR`, `tpDocsAdmissiveis`, `admissivelNoDocumento` (NON_NULL), `compativelComClassTrib` (NON_NULL). Os demais campos são `ALWAYS`. Ordenação: `ORDER BY a.ordem ASC` (`AtividadeSimplesRepository`, linha 38).

`admissivelNoDocumento` só aparece com `tpDoc` informado; `compativelComClassTrib` só com `cClassTrib` informado. `resolverVedadoNaoTributavel` (193-211) trata a incompatibilidade entre atividade não tributável e tpRBSN com `vedadoNaoTributavel` (resulta em `compativelComClassTrib = false` e `disponivel = false` para o código 90 com `cClassTrib` como 000001). Derivação de `disponivel`, `anexosFaltantes` e `modoFatorR`: `DerivacaoAnexosSimples.derivar` (58-88) e `ModoFatorR` (**a confirmar**: regras exatas; ler os dois arquivos no porte). `toDomain`: `AtividadeSimplesService.java:246-270`.

### 12.2 `GET /calculadora/simples-nacional/atividades/{codigo}`

Mesmos parâmetros (`data` obrigatório; `anexos`, `tpDoc`, `cClassTrib` opcionais). `buscarPorCodigo` chama `listar(data, null, ...)` e filtra pelo código; inexistente: 404 SEM corpo; `data` ausente: 400.

### 12.3 `GET /versao`

`VersaoDomain` (NON_NULL), ordem: `versaoApp`, `versaoDb`, `descricaoVersaoDb`, `dataVersaoDb` (formato `yyyy-MM-dd`), `arquivoDb`, `ambiente`. `versaoApp` vem de `info.app.version` (1.0.2); `ambiente` de `versao.ambiente` (valor "testes" nos testes); `arquivoDb` = `calculadora-pro.db`. Dados da base: `VersaoBaseDadosService` via `findTopByOrderByIdDesc` em `VERSAO_BASE_DADO`; tabela vazia lança `IllegalStateException` e resulta em 500. Cabeçalhos `X-CALC-APP-VERSION` e `X-CALC-DB-VERSION` presentes na resposta.

---

## 13. Itens a confirmar e lacunas do material

1. `application.yml` base ausente: context-path e demais propriedades do perfil de nuvem desconhecidos.
2. `calculadora-pro.db` ausente: valores de `TIPO_DFE_CALCULO_SIMPLES_NACIONAL` (casas, máximo de itens, IS, vocabulário), `ENQUADRAMENTO_REGIME_SIMPLES_NACIONAL`, `SITUACAO_ISS_PAR_ALIQUOTA_SIMPLES_NACIONAL`, `issNoSimples`, `admiteBeneficioMunicipal`, linhas NFS-e de `TIPO_RECEITA_BRUTA_SIMPLES_NACIONAL` e a lista de cClassTrib sem tratamento vêm dos testes, não do banco; o conteúdo final depende das migrações V0052 a V0059 e posteriores.
3. Ordem exata dos campos do ProblemDetail (422/400/500), presença de `status` no corpo, formato do `timestamp` (Instant com `date-format`).
4. Corpos dos 400 de parâmetro obrigatório ausente e dos 500.
5. Cabeçalhos `X-CALC-*` nas respostas POST e sua ausência em 422.
6. Textos de `MotivoNaoCalculoSimplesEnum`, dos avisos (E0580, E0536, E0594, "diverge", "incoerente") e do catálogo completo `CodigoValidacaoSimples`.
7. Atribuição dos argumentos de `memoriaCalculo` (6.3).
8. Se pendente/suspenso entra em `totalTributos`.
9. Atividade 09: confirmar o cruzamento entre colunas `anexoSemFatorR` e `anexoComFatorR` frente à regra de negócio (8.6).
10. `descreverRegime` em NFSE com `regApIBSCBSSN` nulo: o Java imprime `"null"` via `String.format`, não lança exceção; reproduzir.
11. Normalização de `cAtivSN` difere entre os endpoints (clássico: `trim`; nao-assistido: `trim` e zero à esquerda).
12. Testes de integração e de unidade não lidos integralmente (`SimplesNacionalControllerTest` clássico, 983 linhas, só os trechos de erro e precisão; `MotivoEstadoSimplesControllerTest` não lido): conferir contra eles antes de homologar o porte.

## 14. Riscos para o porte

- Precisão: alíquotas de até 34 casas multiplicadas por base de 13 inteiros e 2 decimais, e por fator, produzem dezenas de casas; usar decimal exato (nunca `f64`) e arredondar APENAS onde o Java arredonda (2 casas por tributo; `vRBSNitem` e `vBC` arredondados antes de multiplicar a alíquota; alíquota de saída com 4 casas e `stripTrailingZeros`).
- `HALF_EVEN` em todos os pontos, inclusive no `DecimalFormat` da memória de cálculo (e não "round half up" do Rust por padrão).
- `stripTrailingZeros` e mínimo de 2 casas na alíquota exibida; `toPlainString` sem expoente.
- Ordem das validações e acúmulo de erros: o retorno antecipado ocorre só em VSN-016, VSN-017 e `NAO_IMPLEMENTADO`.
- Ordem dos campos JSON, `NON_NULL` versus `ALWAYS`; ordem de `objetos` (por `nObj`, estável, nulos primeiro) e de `resolucaoAliquotas.itens` (entrada).
- `DecimalFormat` pt-BR (milhar `.`, decimal `,`) na memória de cálculo.
- Datas por vigência (fato gerador), nunca a data atual.
