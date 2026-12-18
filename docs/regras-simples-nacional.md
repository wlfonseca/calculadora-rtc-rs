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
| GET | `/versao` | `S/api/versao/controller/VersaoController.java:29-35` (`@GetMapping("/versao")`, sem prefixo do controller) | Versões do app e da base. [revisado] Executado no serviço real como `GET /api/versao` (200). |

`@RequestMapping("calculadora/observabilidade/simples-nacional")` está em `SimplesNacionalController.java:37`. O endpoint "assistido" NÃO existe neste código-fonte.

Context-path e porta: `application-offline.yml` define `server.port: 8082` (linha 79) e `context-path: /api` (linha 81). O `application.yml` base (perfil de nuvem) NÃO veio no código-fonte, portanto o context-path fora do perfil offline é **a confirmar**. Para o porte, assumir `/api` (perfil offline), configurável. [revisado] Confirmado em execução: o serviço da VM do Prumo responde em `http://rtc-simples:8082/api/...` (`/api/versao`, `/api/calculadora/...`); sem o prefixo `/api` a rota não existe. O mesmo serviço em execução tem `ambiente` = `"offline"` em `/api/versao` e responde 200 em `/api/versao/status` (perfil offline ativo), portanto o perfil offline é o que o porte deve replicar.

`/versao/status` só existe no perfil offline (`VersaoOfflineController`) e está fora do escopo; o teste `VersaoControllerTest` confirma 404 em `/versao/status` fora do perfil offline.

### 1.2 Jackson 3 (configuração de serialização)

De `application-offline.yml` (linhas 56-65):

- `use-jackson2-defaults: true`.
- `fail-on-unknown-properties: false`: campos desconhecidos na entrada são IGNORADOS (nunca geram erro). [revisado] Confirmado em execução: `foo` na raiz e `extra` no item foram ignorados; `"numero":"1"` (string) foi aceito e coagido a inteiro (nObj 1); o alias `NCM` em maiúsculo foi aceito; `tpEnteGov` informado é ecoado em `oper` (entre `tpRegimeIBSCBS`/`regApTribSN` e `regimeApuracao`).
- `default-property-inclusion: NON_NULL`: campo nulo não é emitido, exceto nos records que declaram `@JsonInclude(ALWAYS)` (ver 3.x).
- `date-format: yyyy-MM-dd'T'HH:mm:ssXXX` (linha 57) para datas/horas. O `timestamp` dos erros (422, 400 e demais gerados por `createProblem`) usa `Instant`. [revisado] Confirmado em execução: é string ISO-8601 em UTC com sufixo `Z` e fração de segundo de comprimento variável, exatamente o `Instant.toString()` do Java (exemplos reais: `2026-12-18T16:50:26.557843333Z`, `2026-12-18T16:49:52.046661546Z`; o Java omite a fração quando ela é zero e usa 3, 6 ou 9 dígitos). NÃO segue o `date-format` do yml. Valor não determinístico: testes de paridade devem ignorá-lo.

Records de saída usam `@JsonPropertyOrder`: a ordem dos campos no JSON é a ordem declarada em cada record (seção 4).

### 1.3 Respostas

| Situação | HTTP | Corpo |
|---|---|---|
| Cálculo concluído (inclusive com erros por item) | 200 | `ObservabilidadeSimplesDomain` |
| Erros globais de validação (acumulados) | 422 | ProblemDetail com `errors[]` (seção 11.3.1) |
| JSON malformado, corpo ausente ou de tipo errado | 400 | ProblemDetail, tipo "Mensagem incompreensível" (seção 11.3.2) |
| Parâmetro de consulta obrigatório ausente (`data`, `codigo`) ou com tipo inválido (`data=15/03/2027`) | 400 | ProblemDetail com `errors[]` (seção 11.3.2) |
| `anexos`, `tpDoc` ou `cClassTrib` inválidos nas atividades | 400 | ProblemDetail padrão do Spring, SEM `errors[]`, SEM `timestamp` (seção 11.3.2) |
| Método não suportado (ex.: GET na rota de cálculo) | 405 | ProblemDetail padrão do Spring (seção 11.3.3) |
| `Content-Type` diferente de `application/json` num POST de cálculo | 415 | ProblemDetail padrão do Spring (seção 11.3.3) |
| Rota inexistente | 404 | ProblemDetail padrão do Spring (seção 11.3.3); diferente do 404 de corpo vazio dos GET de recurso |
| Exceção genérica não tratada | 500 | ProblemDetail do `handleGenericException` (forma derivada do código; seção 11.3.4). [revisado] Não foi possível provocar um 500 real sem efeito colateral. |
| GET erros com código inexistente | 404 | corpo vazio |
| GET atividades/{codigo} inexistente | 404 | corpo vazio |

Cabeçalhos das respostas 200 de sucesso: `X-CALC-APP-VERSION` e `X-CALC-DB-VERSION`. [revisado] Não vêm de filtro: cada controller chama `versaoAplicacaoService.getHeaders()` (`S/api/versao/service/VersaoAplicacaoService.java:26-27`) no `ResponseEntity.ok()`. Valores reais: `X-CALC-APP-VERSION: 1.0.2` e `X-CALC-DB-VERSION: V0073` (número da versão da última linha de `VERSAO_BASE_DADO`; o banco em produção está em V0073, o código-fonte recebido só tem migrações até V0059). Confirmado em execução: os cabeçalhos aparecem nos 200 de `POST` (clássico e nao-assistido), `GET /atividades`, `GET /atividades/{codigo}` e `GET /versao`; NÃO aparecem em `GET .../erros` (200 nem 404), nem em nenhum 4xx/422 (nem no 404 de corpo vazio das atividades). O `Content-Type` do 200 é `application/json`; o dos erros é `application/problem+json`.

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
- `converterNoFormato` (`ProcessadorItemSimples.java:616-631`) [revisado]:
  - o texto é `trim()`ado ANTES de casar o padrão (`" 007.5 "` vale 7.50; zeros à esquerda valem; `.5`, `5.`, `+5`, `1,5`, `1e3` são inválidos). Ausente = `null` OU em branco (`isBlank`); em branco nunca é "formato inválido".
  - valor negativo SÓ quando começa com `-` E o restante (sem o `-`) casa o padrão: `O valor não pode ser negativo, recebido: '%s'.` Qualquer outra coisa (inclusive `-abc`) cai em `O valor não é um número decimal válido, recebido: '%s'. Informe %s.` (o segundo `%s` é a descrição de formato acima).
  - Nas duas mensagens o `%s` recebido é o texto ORIGINAL, sem trim (com espaços, se vierem). [confirmado em execução: `-abc` produz "não é um número decimal válido"; `-5` produz "não pode ser negativo"]
  - Ausência (`validarDecimal`, `ProcessadorItemSimples.java:577-584`): detail fixo `O campo é obrigatório e não foi informado.`; ausência de alíquota exigida (`validarAliquota`, 553-564): `A alíquota é exigida para o cálculo do item e não foi informada.`
  - Ordem: o teste de negativo vem antes do teste do padrão (o teste de integração `entradaForaDoFormato_eErroDeItem_semConverterNotacaoCientifica` confirma que `-2.75` produz VSN-005 com o texto "não pode ser negativo").
- Serialização de saída [revisado, confirmado em execução]: o serializador monetário lança `IllegalArgumentException` para valor negativo (inalcançável: entrada negativa nunca chega ao cálculo). Alíquota nula é OMITIDA (NON_NULL), nunca `"0.00"`. Exemplo de borda: alíquota de entrada `999.9999999999999999999999999999999999` sai `pCBSSN = "1000.00"` (arredonda a 4 casas antes de `stripTrailingZeros`), e na `memoriaCalculo` sai `1.000,00%`.
- `TRBS_FATOR_RECEITA` é `REAL` no SQLite (0.0, 0.5, 1.0): ler como decimal exato desses três valores; o produto `vRBSNitem × fator` só aparece em `vBC` e em `valorTributo`.

Vetores dourados de arredondamento (teste `Teste_SimplesNacionalCalculoService`, integração `SimplesNacionalControllerTest:915-980`):

- 987654.32 × 1.6839379378389463610262954% = 16631.49 (usa TODAS as casas da alíquota na conta; a saída exibe `pCBSSN` = `1.6839`). Com 1.6839 daria 16631.11.
- IBS: 987654.32 × 0.01867380622521988789135487% = 184.43; `pIBSSN` exibido `0.0187`.
- 160.40 × 1.25% = 2.005 → 2.00 (HALF_EVEN); 160.40 × 2.75% = 4.411 → 4.41; `totalItem` = 6.41.
- [revisado] Base 950.00 + vIS 50.00: na carga atual o vIS NÃO compõe a receita, logo `vRBSNitem` = 950.00 (não 1000.00); vIBS = 11.875 → 11.88 (HALF_EVEN: 7 é ímpar, sobe), vCBS = 26.125 → 26.12 (2 é par, fica); totalItem = 11.88 + 26.12 + 50.00 = 88.00 (`Teste_SimplesNacionalCalculoService.java:182-191`). Só com a flag `impostoSeletivoCompoeReceita` ligada (hipótese de teste, linhas 199-202) o `vRBSNitem` seria 1000.00.
- Bordas confirmadas em execução no Java (clássico, CRT=1): 0.50 × 1.00% = 0.005 → `0.00`; 0.50 × 1.50% = 0.0075 → `0.01`; 2.50 × 1.00% = 0.025 → `0.02`; 3.50 × 1.00% = 0.035 → `0.04`; 1.50 × 1.00% = 0.015 → `0.02`; 0.01 × 50% = 0.005 → `0.00`; 7.50 × 0.50% = 0.0375 → `0.04`; alíquota exibida `0.12345` → `0.1234` (HALF_EVEN), `0.12355` → `0.1236`.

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
- `totalTributos` = IBS devido + CBS devido + IS, somando os que estiverem presentes (e só quando algum estiver presente; [revisado] Confirmado em `TotalSimplesDomain.java:121-125`: `totalTributos` = soma dos NÃO nulos entre `vIBSSNtot`, `vCBSSNtot` e `totalIs` (somente devidos; pendente/suspenso NÃO entra) e só é calculado se algum dos três existir; a soma usa `ArredondamentoUtils.totalizar`).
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

1. Validação global (`validarCamposGlobais`, linhas 187-209), acumulando TODOS os erros (não para no primeiro), na ordem de EMISSÃO dos erros [revisado; a versão anterior listava itens antes do escopo e a ordem estava errada. Conferido em execução: um corpo `{}` devolve `#/id`, `#/versao`, `#/data`, `#/tpDoc`, `#/CRT`, `#/itens`; um corpo com `tpEnteGov` inválido devolve `tpEnteGov` ANTES de `itens`]:
   1. `id` ausente ou em branco: VSN-013, pointer `#/id`, detail `O identificador da operação (id) é obrigatório.`;
   2. `versao` ausente ou em branco: VSN-013, pointer `#/versao`, detail `A versão do payload (versao) é obrigatória.`;
   3. data (`validarData`, 349-362): VSN-012 (ausente: `A data do fato gerador é obrigatória.`; inválida: `Data inválida, recebido: '%s' (esperado YYYY-MM-DD).`, onde `%s` é o valor ORIGINAL sem trim; `LocalDate.parse(data.trim())`);
   4. escopo (`validarEscopo`, 229-304, ver abaixo): tpDoc, CRT, tpRegimeIBSCBS;
   5. `tpEnteGov` (`validarTpEnteGov`, 316-326): VSN-024;
   6. itens nulo ou vazio: VSN-011, pointer `#/itens`, detail `A lista de itens é obrigatória e não pode estar vazia.`
   Se houver algum erro global, lança `ErrosCalculoException` (HTTP 422). As mensagens de todos os erros globais estão na seção 11.6.
2. Busca do regime pela tabela de enquadramento (data do fato gerador); sem linha: erro global VSN-026 com ponteiro `#/CRT` (106-113).
3. Se `tpEnteGov` é 2, 3 ou 4: busca do fator de transição na data; sem linha: VSN-025 (121-130).
4. Contexto: `ContextoItemSimples.classico` (142-143): vocabulário nulo, SEM completar cAtivSN com zero, IS obrigatório, alíquotas com precisão integral.
5. Processamento de cada item em paralelo (threads virtuais), mantendo a ordem de entrada na coleta; alíquotas vêm do próprio item (`validarAliquota`, 175-183).
6. Ordenação de `objetos` por `nObj` (estável, nulos primeiro), montagem dos totais, `oper` e resposta.

Regras de escopo (229-304), em ordem:

- `tpDoc` ausente ou em branco: VSN-014. Caso contrário, `parseInteiro` (trim + `Integer.valueOf`, nulo se inválido): não numérico: VSN-015 com a mensagem "Tipo de documento não suportado..."; se `data` válida e `tpDocSemTratamentoCalculadora`: VSN-015 com a mensagem "...ainda não possui tratamento implementado..."; senão se `data` válida e `!tpDocSuportado`: VSN-015 com a mensagem "Tipo de documento não suportado...". Com data inválida a checagem de vigência é omitida (só o não numérico gera erro). Textos na seção 11.6.
- `CRT` fora de 1 a 4 ou não numérico: VSN-016 e retorno antecipado do bloco de escopo (tpRegimeIBSCBS não é avaliado).
- `tpRegimeIBSCBS` informado (não em branco) e fora de {1,2}: VSN-017 e retorno antecipado.
- Incoerência (cadeia `if / else if`, no máximo UM erro VSN-018): CRT=4 com tpRegimeIBSCBS informado; senão CRT 1 ou 2 com tpRegimeIBSCBS=2; senão CRT=3 com tpRegimeIBSCBS=1.
- Fora do escopo: três `if` INDEPENDENTES (podem acumular, depois do VSN-018): VSN-019 se CRT=4 (pointer `#/CRT`); VSN-019 se tpRegimeIBSCBS=1 (pointer `#/tpRegimeIBSCBS`); VSN-019 se CRT=3 sem tpRegimeIBSCBS informado (pointer `#/CRT`). [revisado] Confirmado em execução: `CRT=4` + `tpRegimeIBSCBS=2` devolve VSN-018 e VSN-019 (nessa ordem); `CRT=1` + `tpRegimeIBSCBS=1` devolve só VSN-019 (`#/tpRegimeIBSCBS`); `CRT=3` sem regime devolve só VSN-019 (`#/CRT`).

Testes confirmam: CRT=1 com tpRegime=1 resulta em 422 VSN-019 (`SimplesNacionalControllerTest:747`); CRT=4 VSN-019; CRT 1 com tpRegime 2 VSN-018; CRT 3 sem tpRegime VSN-019; tpDoc 91 não suportado (carga dos testes unitários) VSN-015; tpDoc 77, 94, 95, 96 VSN-015.

### 5.2 Endpoint nao-assistido: `CalculoSimplesUnificadoService.processar` (`S/api/simplesnacional/service/CalculoSimplesUnificadoService.java:137-218`)

1. Validação global (`validarCamposGlobais`, 390-426), erros acumulados NESTA ordem de emissão: id (VSN-013), versão (VSN-013), data (VSN-012), `tpEnteGov` (VSN-024), itens nulo/vazio (VSN-011). [revisado] Mensagens idênticas às do clássico (seção 11.6). A validação de `tpDoc` vem DEPOIS (passo 2), logo no nao-assistido o erro de `tpDoc` aparece APÓS `itens` na lista (conferido em execução: corpo com id/versão ausentes, data `2027-02-30`, tpDoc `abc`, tpEnteGov `7`, itens `[]` devolve `#/id`, `#/versao`, `#/data`, `#/tpEnteGov`, `#/itens`, `#/tpDoc`; no clássico `#/tpDoc` e `#/CRT` vêm entre `#/data` e `#/tpEnteGov`).
2. `validarDocumento` (435-463), [revisado] em ordem: `tpDoc` ausente/em branco: VSN-014 (retorna); `tpDoc` inteiro e data válida e `tpDocSemTratamentoCalculadora`: VSN-015 `Tipo de documento fiscal (tpDoc) de código %d ainda não possui tratamento implementado no cálculo do Simples Nacional.` (retorna); `tpDoc` não inteiro: VSN-015 `Tipo de documento não suportado pelo cálculo do Simples Nacional, recebido: '%s'.` (com data inválida e `tpDoc` inteiro, NENHUM erro de tpDoc e o documento fica nulo, então os passos 3 e 6 são pulados); sem linha vigente em `TIPO_DFE_CALCULO_SIMPLES_NACIONAL` na data: a mesma mensagem "não suportado". Datas anteriores a 2027-01-01 caem aqui (VSN-015) e nunca chegam ao VSN-025.
3. `validarRegime` (478-490): resolve o vocabulário (CRT ou NFSE) pela tabela `TIPO_DFE_CALCULO_SIMPLES_NACIONAL`:
   - Vocabulário NFSE: `CRT` e `tpRegimeIBSCBS` são PROIBIDOS (VSN-033).
   - Família CRT: `opSimpNac`, `regApIBSCBSSN` e `regApTribSN` são PROIBIDOS (VSN-033).
4. `validarRegimeCrt` (502-535): VSN-016, 017, 018 (regras do clássico, [revisado] com uma diferença de texto no CRT=4 com `tpRegimeIBSCBS=2`, ver 11.6; aqui NÃO há VSN-019 nesta fase: MEI e regime normal puro viram VSN-019 só pelo enquadramento, passo 7; e CRT=1 com `tpRegimeIBSCBS=1` NÃO é erro: vira `SOMENTE_RECEITA`, ver 8.3).
5. `validarRegimeNfse` (542-555) e `validarCampoNfse` (557-574): VSN-030, 031, 032. Optantes são `opSimpNac` 3 e 4 (linha 93). Domínio dos campos: 1 a 3. Obrigatórios com optantes; proibidos com `opSimpNac` 1 ou 2.
6. `validarQuantidadeItens` (466-475): VSN-034, mensagem `O documento %s admite %s, recebidos %d.` onde o segundo `%s` é `exatamente 1 item` ou `no máximo N itens`.
7. Regime pela tabela de enquadramento; sem linha: VSN-019 via `erroForaDoEscopo` (588-613).
8. Fator de transição: VSN-025 (165-174), mesma regra do clássico.
9. `fonte.obter` (obtenção das alíquotas efetivas, `SimplesNacionalNaoAssistidoService.FonteRequisicao.obter`, 67-88) só quando o regime `calculaTributos` (177): `aliquotasEfetivas == null` resulta em VSN-039 com ponteiro `#/aliquotasEfetivas`; formato inválido resulta em erro global VSN-005/007 com caminho completo (ex.: `#/aliquotasEfetivas/anexoIII/semRedistribuicaoISS/pCBSSN`, linhas 125-141). `semRedistribuicaoISS` só é considerado se algum de seus campos foi informado (110-114).
10. Avisos (361-377): regime `geraIbs` igual a `impedimentoSublimite` gera aviso "diverge"; `regApIBSCBSSN=2` com `regApTribSN=1` gera aviso "incoerente". Textos exatos [revisado, de `CalculoSimplesUnificadoService.java:361-377`]:
    - divergência (só quando a linha de alíquotas existe e `geraIbs == impedimentoSublimite`): `Regime de apuração %s (%s) diverge do indicador de impedimento por sublimite da linha de alíquotas (%s)`, com `%s` = código do regime (ex.: `SN_PLENO`), `descreverRegime` e `true`/`false` do impedimento. `descreverRegime`: vocabulário NFSE: `opSimpNac=%d, regApIBSCBSSN=%d` (`%d` com valor nulo imprime `null`, sem exceção); vocabulário CRT: `CRT=%d` ou, com tpRegimeIBSCBS, `CRT=%d, tpRegimeIBSCBS=%d`;
    - `regApIBSCBSSN=2` com `regApTribSN=1`: `regApIBSCBSSN 2 (excesso de sublimite) com regApTribSN 1: incoerente — quem excede o sublimite tem o ISS fora do Simples Nacional` (o travessão é U+2014).
    Os avisos vão em `resolucaoAliquotas.avisos` (só existe quando o regime calcula tributos).
11. Resolução de alíquotas por item (`resolvedor`, 234-329): `EscolhaParAliquotasService` (seção 7). Só é chamada se o regime calcula tributos (senão o item não tem resolução e o bloco `resolucaoAliquotas` some). [revisado] Sequência do resolvedor: (i) atividade nula (ausente ou inexistente): resolução `{numero, cAtivSN (normalizado ou null), demais null, motivo ATIVIDADE_DESCONHECIDA, avisos []}` e SEM par; (ii) se a atividade é admissível: `avaliarCamposIss` (7.2) e os fatos `tribISSQN/tpRetISSQN/tpBM` válidos entram no mapa de fatos (junto com `CRT`, `regApIBSCBSSN`, `regApTribSN` da operação); (iii) `escolher` (7.1); (iv) `FATOR_R_AUSENTE`: erro VSN-040, ponteiro `#/aliquotasEfetivas/fatorR`, detail `O fatorR é exigido: a atividade %s é sujeita ao fator "r" (Anexo III ou V).` (as aspas são ASCII `"`), MESMO que o tpRBSN não exija alíquota; (v) se `escolha.caminhoPar != null`: CBS nula no par com origem em tabela vira `NAO_CALCULADO` (só no assistido); senão `exigir` (301-316): alíquota exigida e nula gera VSN-004 (CBS, `pCBSSN`) e/ou VSN-006 (IBS, `pIBSSN`), CBS ANTES de IBS, ponteiro `#/aliquotasEfetivas/{caminhoPar}/{pCBSSN|pIBSSN}` (ex.: `#/aliquotasEfetivas/anexoIII/semRedistribuicaoISS/pIBSSN`), detail `A alíquota %s do anexo %s é exigida para o cálculo do item e não está na linha de alíquotas.` (par único, anexos I e II) ou `A alíquota %s do anexo %s (par %s redistribuição do ISS, regra %s) é exigida para o cálculo do item e não está na linha de alíquotas.` (par = `sem` só se o tipo é `SEM_REDISTRIBUICAO` e o par "sem" existe na linha; senão `com`; regra = nome do enum, ex.: `PADRAO`, `ISS_NAO_INCIDE`). Verificado em execução (NFS-e, linha sem `pIBSSN` do anexo III): `VSN-006` com `#/aliquotasEfetivas/anexoIII/pIBSSN` e a mensagem acima.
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
   - documentos sem IS (NFS-e): `validarImpostoSeletivoNaoAdmitido` (591-603): ausente/em branco é aceito; fora do formato ou negativo é VSN-003 (mesmos textos de `converterNoFormato`); valor válido diferente de zero resulta em VSN-035 (`O documento não tem Imposto Seletivo: o valor deve ser zero ou não ser informado, recebido: '%s'.`, ponteiro `valorImpostoSeletivo`); o resultado é SEMPRE nulo (sem `IS` no `tribCalc`, sem `totalIs`).
   - [revisado] vIS ausente e vIS fora do formato usam o MESMO código VSN-003 (`CodigoValidacaoSimples.IS_INVALIDO` nos dois argumentos), ponteiro `#/itens/{i}/valorImpostoSeletivo`. Conferido: `-5` resulta em "não pode ser negativo"; `1.234` resulta em "não é um número decimal válido ... até 13 dígitos inteiros e até 2 casas decimais".
7. (g) `resolverTipoReceitaBruta` (445-483), ponteiro `#/itens/{i}/cClassTrib`, [revisado] textos literais: VSN-020 (em branco/nulo) `O código de classificação tributária (cClassTrib) é obrigatório e não foi informado.`; VSN-021 (`buscarVigentes` vazio) `O cClassTrib '%s' não existe ou não está vigente na data '%s': o tpRBSN não pôde ser determinado.`; VSN-022 (`contarVinculosComTpDoc` = 0) `O cClassTrib '%s' não é admissível para o tipo de documento fiscal %d.`; VSN-026 (sem linha de `TIPO_RECEITA_BRUTA` vigente) `Não há parametrização de efeito vigente para o tipo de receita bruta tpRBSN=%d na data '%s'.` O código é `trim()`ado antes das consultas; `data` aparece em `yyyy-MM-dd`. Em VSN-020/021/022 o método devolve nulo; em VSN-026 devolve a classificação com `tipoReceita` nulo.
8. (h) `validarPorClassificacao` de nomenclatura (270; seção 9).
9. (i) Se o regime calcula tributos: `validarCAtivSN` (514-540) e o resolvedor de alíquotas. `cAtivSN` inválido NÃO é erro de entrada (gera motivo de não cálculo); VSN-023 surge quando a atividade é não tributável e o tpRBSN a veda.
10. (j) Se houver erros acumulados: estado `INCONSISTENCIA_ENTRADA`, sem `tribCalc`. Transição do coletor: `CALCULADO` passa a `INCONSISTENCIA_ENTRADA` ao primeiro erro.
11. (k) Senão: `calcularItem` (seção 6). Qualquer exceção resulta em `FALHA_TECNICA`, VSN-999, ponteiro `#/itens/N`, `detail = ex.getMessage()` (323-329).

`nObj` de um item com erro: `nObj != null ? nObj : index + 1` (índice base 0 mais 1). Ponteiros de erro de item: `#/itens/{index}/{campo}`.

[revisado] Detalhes confirmados no Java e em execução:
- Ordem de emissão dos erros DENTRO do item: `numero` (VSN-010), [NAO_IMPLEMENTADO encerra antes de tudo], `baseCalculo` (VSN-001/002), nomenclatura estrutural (VSN-041/049/050/051), vIS (VSN-003), cClassTrib (VSN-020/021/022/026), nomenclatura por classificação, `cAtivSN` incompatível (VSN-023), alíquotas CBS ANTES de IBS (VSN-004/005 e depois VSN-006/007). Exemplo executado: item `{}` no clássico devolve VSN-010, VSN-001, VSN-003, VSN-020 (nessa ordem); item com vIS `-5`, `pCBSSN="abc"`, `pIBSSN="-1"` devolve VSN-003, VSN-005, VSN-007.
- Alíquotas no clássico: o resolvedor roda sempre que `calculaTributos` (processarItem 277-293), com `cbsExigida = atividade.valida() && tipoReceita != null && exigeAliquota` e `ibsExigida = cbsExigida && geraIbs`; ausente só é erro se exigida. Formato inválido (ou negativo) é SEMPRE erro quando informado, mesmo com alíquota não exigida (ex.: tpRBSN 0) e mesmo com `cAtivSN` inválido. `pIBSSN` informado com `geraIbs = false` é usado só como insumo de compra governamental.
- VSN-023 (`cAtivSN` incompatível com cClassTrib; detail `O código de atividade '%s' (Operações não Tributáveis) é incompatível com cClassTrib de tpRBSN=%d.`, ponteiro `#/itens/{i}/cAtivSN`) só é emitido quando a atividade é vigente E admissível no tpDoc E `naoTributavel` E o tpRBSN tem `vedadoNaoTributavel`. Com atividade 90 e cClassTrib tpRBSN 0 (ex.: 410001) o item calcula (CALCULADO, tudo zero).
- NAO_IMPLEMENTADO (VSN-027): ponteiro `#/itens/{i}/cClassTrib`; detail `A classificação tributária '%s' ainda não possui tratamento implementado no cálculo do Simples Nacional na data '%s'. Essa funcionalidade está prevista no roadmap e será disponibilizada em versão futura.` O estado é atribuído incondicionalmente, mas como a verificação roda ANTES de qualquer outra, a lista `erros` desse item tem só esse erro (só pode vir com VSN-010 se `numero` for nulo, já que (a) roda antes).
- FALHA_TECNICA (`addFalhaTecnica`, 97-103): ponteiro `#/itens/{index}` (sem campo), `detail = ex.getMessage()` (omitido do JSON se nulo), `nObj` do item com fallback `index+1`. Nenhum caminho normal a alcança (o VSN-025 global impede fator nulo).
- Item `null` dentro de `itens`: clássico: HTTP 500 (NPE em `item.numero()`, ver 11.3); nao-assistido: vira item vazio (`itemSeguro`) e produz os erros de campo ausente (VSN-010, VSN-001, VSN-003 se IS exigido, VSN-020).
- `resolucaoAliquotas.itens` de itens com erro continua existindo (ex.: item com VSN-036 mostra o par `COM_REDISTRIBUICAO` resolvido). No NAO_IMPLEMENTADO a resolução é `{numero, cAtivSN normalizado, motivo ITEM_NAO_IMPLEMENTADO, demais null}` (`naoAvaliado`, 290-293).

Precedência do motivo de não cálculo (`motivoNaoCalculo`, 344-362): `CATIVSN_AUSENTE`, `CATIVSN_DESCONHECIDO`, `CATIVSN_INADMISSIVEL_NO_DOCUMENTO` (usa `siglaDfe` ou o texto "informado", e o `tpDoc`), `ANEXO_SEM_ALIQUOTA_CBS`. Textos em `MotivoNaoCalculoSimplesEnum` (linhas 38-62), [revisado] transcritos literalmente; o `codigo` serializado é o nome do enum e a `descricao` passa por `String.format` quando há parâmetros (`descrever`, 68-70):
- `REGIME_SOMENTE_RECEITA`: `O optante apura o IBS e a CBS pelo regime regular, fora do Simples Nacional; o item leva ao Simples apenas a receita bruta.`
- `CATIVSN_AUSENTE`: `O código de atividade do Simples Nacional (cAtivSN) não foi informado; sem ele o IBS e a CBS do item não são calculados (NT 2026.005, §5.3.3).`
- `CATIVSN_DESCONHECIDO` (`%s` = código): `O código de atividade '%s' não existe ou não está vigente na data do fato gerador; o IBS e a CBS do item não são calculados.`
- `CATIVSN_INADMISSIVEL_NO_DOCUMENTO` (`%s` = código, sigla do documento, tpDoc): `A atividade '%s' não é admitida no tipo de documento %s (tpDoc %s); o IBS e a CBS do item não são calculados.`
- `ANEXO_SEM_ALIQUOTA_CBS` (`%s` = anexo I a V): `A Tabela de Alíquotas Efetivas do Simples Nacional não traz a alíquota de CBS do Anexo %s para o contribuinte no período; o IBS e a CBS do item não são calculados.`
Conferido em execução (classico, CRT 1, tpDoc 55): `cAtivSN=77` produz `CATIVSN_DESCONHECIDO` com `'77'`; `cAtivSN=07` produz `CATIVSN_INADMISSIVEL_NO_DOCUMENTO` com `A atividade '07' não é admitida no tipo de documento NF-e (tpDoc 55); ...` (a sigla vem de `TIPO_DFE`); sem `cAtivSN`, `CATIVSN_AUSENTE`; CRT 1 com `tpRegimeIBSCBS=1` no nao-assistido produz `REGIME_SOMENTE_RECEITA`. O `motivoEstado` é um objeto `{ "codigo": "...", "descricao": "..." }`.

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
10. [revisado, confirmado em execução] Casos de borda do passo a passo:
    - Alíquota nula e `valorTributo` = 0 (`aliquota == null` OU `fatorReceita == 0`): `vIBSSN`/`vCBSSN` saem `0.00` (não nulos), `pIBSSN`/`pCBSSN` ficam omitidos quando a alíquota é nula. Ex.: clássico, tpRBSN 0, cAtivSN 01 sem alíquotas: `vRBSNitem` 0.00, `vBC` 0.00, `vIBSSN`/`vCBSSN` 0.00, `IS`, `totalItem` 0.00, sem `pIBSSN`/`pCBSSN`.
    - tpRBSN 0, 2, 3 e 9 (fator 0): `vBC` = 0.00 e tributos 0.00 mesmo com alíquota informada (a alíquota informada continua sendo exibida em `pXXXSN`); tpRBSN 0 também zera `vRBSNitem` (`compoeReceita` = 0); tpRBSN 2, 3 e 9 mantêm `vRBSNitem` = base.
    - tpRBSN 4 (pendente/suspenso, fator 1): `vBC` cheio, `vXXXSN` = 0.00, `vXXXPendSusp` = valor; `totalItem` só soma o devido (+ IS). Em CRT=1 (`SN_PLENO`): `vIBSPendSusp` 12.50 / `vCBSPendSusp` 27.50 sobre 1000.00 com 1.25/2.75. Em CRT=3 + tpRegime 2 o destino pendente é ZERO: tudo 0.00. Em CRT=2: `vCBSSN` 0.00 e `vCBSPendSusp` 27.50, sem campos de IBS.
    - Total: a ordem de somatório não importa (soma exata de decimais com 2 casas); o resultado mantém 2 casas.
    - `IS` e `totalItem`: NÃO há `IS` nem `totalIs` na NFS-e (IS não admitido). Itens `NAO_CALCULADO` não contribuem para `vBC`, `vIBSSNtot`, `vCBSSNtot`, `totalIs`, `totalTributos`, só para `vRBSNtot`; `total` sai só com `vRBSNtot` quando todos os itens são `NAO_CALCULADO` (ex.: `SOMENTE_RECEITA`).
    - tpRBSN 5 (fator 0.5): fórmula `vBC = round2(vRBSNitem × 0.5)`, `vXXX = round2(vRBSNitem × 0.5 × aliq/100)`. Nenhum cClassTrib da carga inicial (V0011) tem tpRBSN 5; a base ativa (`X-CALC-DB-VERSION` = V0073) pode ter. Não executado: **a confirmar** com um cClassTrib de tpRBSN 5.

### 6.2 Compra governamental (`aplicarDeslocamentoCbsIbs`, 333-357)

- `tpEnteGov == null`, ou ambas as alíquotas nulas: sem alteração.
- União (`tpEnteGov = 1`): `pCBS' = pCBS + pIBS`, `pIBS' = 0` (alíquota nula tratada como zero).
- 2, 3 ou 4 (estados, DF, municípios): `pIBS' = pIBS + f × pCBS`, `pCBS' = (1 − f) × pCBS`, onde `f` é o fator de transição vigente na data (tabela `TRANSICAO_ALIQUOTA_COMPRA_GOV_SIMPLES_NACIONAL`, seção 8.5). Se `f` for nulo, `Objects.requireNonNull` lança exceção, capturada e transformada em `FALHA_TECNICA` com VSN-999 (inalcançável na prática: VSN-025 global barra antes).
- [revisado] Detalhes: (i) o desvio só roda se `tpEnteGov` não é nulo E ao menos uma das duas alíquotas é não nula; uma só nula vale 0 (então `pIBS'`/`pCBS'` ficam ambos não nulos mesmo que a entrada tivesse só um). Se AMBAS são nulas (ex.: tpRBSN que não exige alíquota, sem alíquotas informadas), nada muda e `pIBSSN`/`pCBSSN` continuam omitidos da saída. (ii) Soma/produto exatos, sem arredondamento; com `f` = 0.00 (2027-2028) o resultado é `pIBS + 0 × pCBS` = `pIBS` e `(1 − 0) × pCBS` = `pCBS`, com escala maior (irrelevante na saída). (iii) CRT=2 com ente 2/3/4 e `f` = 1.00 (2033+): `pCBS'` = 0 e a CBS sai `0.00`, `pCBSSN` = `0.00`. (iv) Em CRT=2 a `pIBSSN` não é exibida mesmo participando da conta. (v) Conferido em execução (2029-06-01, f = 0.10, base 987654.32, pIBS 0.01867380622521988789135487, pCBS 1.6839379378389463610262954): ente 2 resulta em `pIBSSN` 0.1871, `pCBSSN` 1.5155, vIBS 1847.58, vCBS 14968.34; ente 1 resulta em `pIBSSN` 0.00, `pCBSSN` 1.7026, vCBS 16815.92; a data 2030-01-01 usa f = 0.20 (ex.: 1000.00, 1.25/2.75: pIBS 1.80, pCBS 2.20).
- Vetores: União com pIBS 1.25 e pCBS 2.75 resulta em pCBS 4.00, vCBS 40.00 sobre base 1000; Estado com f = 0.10 resulta em pIBS 1.525 e pCBS 2.475.
- NFS-e (2 casas): 2.2154 vira 2.22 e 0.0257 vira 0.03; base 10000: vCBS 222.00, vIBS 3.00, totalItem 225.00. NFS-e com União: 2.2154 + 0.0257 = 2.2411 vira 2.24; vCBS 224.00. [revisado] NFS-e com ente estadual em 2029-06-01 (f = 0.10), mesma linha/atividade 07: `pIBS'` = 0.0257 + 0.1 × 2.2154 = 0.24724 → `0.25`; `pCBS'` = 0.9 × 2.2154 = 1.99386 → `1.99`; vIBS 25.00, vCBS 199.00, totalItem 224.00 (executado; o arredondamento a 2 casas é HALF_EVEN sobre o valor transformado EXATO). Na NFS-e a `resolucaoAliquotas.itens[].pIBSSN/pCBSSN` continua com o par ORIGINAL da linha (`0.0257`/`2.2154`), antes de transformação e arredondamento.

### 6.3 `memoriaCalculo` (249-268)

Texto produzido com `String.format`:

`Receita bruta do Simples Nacional de R$ %s (%s). A base de cálculo utilizada é de R$ %s, com alíquota efetiva de %s%%. Valor devido de R$ %s e pendente/suspenso de R$ %s.`

- Money: `DecimalFormat("#,##0.00")` com símbolos pt-BR (milhar `.`, decimal `,`), `HALF_EVEN`.
- Percentual: `DecimalFormat("#,##0.00##")` pt-BR, `HALF_EVEN`, aplicado à alíquota EXATA (já pós-transformação e arredondamento do leiaute).
- [revisado] Ordem dos argumentos confirmada em `SimplesNacionalCalculoService.java:249-256`: `formatarMoeda(vRBSNitem)`, `tipoReceita.getDescricao()` (a descrição do tpRBSN, ex.: `Receita bruta - interna`), `formatarMoeda(vBC)`, `formatarPercentual(aliquota)`, `formatarMoeda(valor.devido())`, `formatarMoeda(valor.pendenteSuspenso())` (nulo vira 0). Exemplo real executado (base 1000.00, pCBSSN 2.75): `Receita bruta do Simples Nacional de R$ 1.000,00 (Receita bruta - interna). A base de cálculo utilizada é de R$ 1.000,00, com alíquota efetiva de 2,75%. Valor devido de R$ 27,50 e pendente/suspenso de R$ 0,00.`
- `memoriaCalculo.ibs` é nulo (omitido) quando o IBS não é gerado.
- [revisado, confirmado em execução] Detalhes da formatação: (i) o `DecimalFormat` é recriado a cada chamada com `DecimalFormatSymbols` de `pt-BR` (milhar `.`, decimal `,`) e `RoundingMode.HALF_EVEN`; valor nulo vira `BigDecimal.ZERO`. (ii) Dinheiro: sempre 2 casas, milhar agrupado em 3 (`R$ 987.654,32`, `R$ 9.999.999.999.999,99`, `R$ 99.999.999.999.999,90`). (iii) Percentual `#,##0.00##`: no mínimo 2 e no máximo 4 casas, ZEROS EXTRAS removidos (`2.475` → `2,475`; `0.5` → `0,50`; `1.00` → `1,00%`; `0.12345` → `0,1234`; `0.12355` → `0,1236`; `999.99999...` → `1.000,00`), e agrupamento de milhar (`1.000,00%`). Importante: o percentual é formatado a partir da alíquota exata (já transformada), NÃO da string de saída `pCBSSN`, mas a regra de 4 casas HALF_EVEN dá o mesmo texto de `pXXXSN` trocando `.` por `,`. (iv) Alíquota nula (ex.: tpRBSN 0 sem alíquota informada no clássico) vira `0,00%` no texto, enquanto `pCBSSN`/`pIBSSN` ficam OMITIDOS no JSON. (v) Em CRT=2 o JSON traz só `memoriaCalculo.cbs` (a chave `ibs` some). (vi) `valor.devido()` / `valor.pendenteSuspenso()` são os valores já repartidos: item pendente/suspenso (tpRBSN 4, CRT 1) traz `Valor devido de R$ 0,00 e pendente/suspenso de R$ 27,50.`; CRT 3 + tpRegime 2 com tpRBSN 4 (destino ZERO) traz `R$ 0,00` nos dois. (vii) Itens `NAO_CALCULADO` NÃO têm `memoriaCalculo`. (viii) O parêntese usa a `tpRBSNDescricao` da linha vigente (ex.: `Receita bruta - exportação indireta`, `Não é receita bruta`).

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

Observação [revisado]: o caso "IS" NÃO implica que o vIS compõe a base: com a carga oficial (`impostoSeletivoCompoeReceita` falso em todas as vigências) `vRBSNitem` = 950.00 (só `baseCalculo`) e os valores 11.88/26.12 saem de 950.00 × 1.25% e 950.00 × 2.75%; o vIS de 50.00 só entra no `totalItem` (11.88 + 26.12 + 50.00 = 88.00). O ramo com a flag ligada (hipótese de teste, `Teste_SimplesNacionalCalculoService.java:199-202`) daria `vRBSNitem` = 1000.00. Para o porte, tratar a flag como PARÂMETRO lido da tabela `TIPO_RECEITA_BRUTA_SIMPLES_NACIONAL.TRBS_IN_IS_COMPOE_RECEITA`, e reproduzir ambos os ramos.

---

## 7. Resolução de alíquotas no nao-assistido

### 7.1 Escolha do par: `EscolhaParAliquotasService.escolher` (`S/api/simplesnacional/service/EscolhaParAliquotasService.java:235-308`)

Regras, em ordem:

[revisado] Retorno de `escolher` (record `EscolhaParAliquotas(anexo, tipoAliquota, regra, par, parSemRedistribuicaoAusente, caminhoPar, motivo)`; a resolução do item expõe `anexoAplicado`, `tipoAliquota`, `regraAliquota`, `pIBSSN`, `pCBSSN`, `motivo`):

1. DOCUMENTO: atividade inadmissível no documento: `anexo = null`, `tipoAliquota = null`, `regra = DOCUMENTO`, sem par, `caminhoPar = null`, `motivo = ATIVIDADE_INADMISSIVEL_NO_DOCUMENTO`. (Executado: `regraAliquota: "DOCUMENTO"`, `tipoAliquota: null`, `anexoAplicado: null`.) A decisão de admissibilidade vem do `validarCAtivSN`, não daqui.
2. ATIVIDADE_NAO_TRIBUTADA: atividade sem anexos (código 90; `anexoComFatorR == null && anexoSemFatorR == null`): `ParAliquotasSimples.ZERO` (0/0), `tipoAliquota = SEM_ALIQUOTA`, `regra = ATIVIDADE_NAO_TRIBUTADA`, `anexo = null`, `caminhoPar = null`, `motivo = ATIVIDADE_SEM_ANEXO`. ATENÇÃO: `ZERO` é `BigDecimal.ZERO` (escala 0): em `resolucaoAliquotas.itens[]` as alíquotas saem `"0"` e `"0"` (texto integral, sem `.00`), enquanto em `tribCalc` (pós-cálculo) saem `"0.00"`. Executado: cAtivSN 90 + cClassTrib 410001 (tpRBSN 0) resulta em item `CALCULADO` com `pIBSSN`/`pCBSSN` `0.00`.
3. Escolha do anexo: se `anexoComFatorR != null` e `linha.fatorR == null`, resulta em retorno com `anexo/tipo/regra/par` nulos e `motivo = FATOR_R_AUSENTE` (o chamador converte em VSN-040, ver 5.2 item 11); senão `anexo = fatorR ? anexoComFatorR : anexoSemFatorR`; se `anexoComFatorR == null` usa-se SEMPRE `anexoSemFatorR` e `fatorR` é irrelevante. [revisado, confirmado em execução na atividade 09: `fatorR=true` resulta em Anexo III, `fatorR=false` resulta em Anexo V (`anexoComFatorR` = III, `anexoSemFatorR` = V; ver 8.6).]
4. ANEXO_SEM_ISS: anexos I e II usam o par único (`PAR_UNICO`).
5. Anexos III a V:
   - `impedimentoSublimite` resulta em `ISS_FORA_DO_SIMPLES` (`SEM_REDISTRIBUICAO`);
   - senão, uma situação cadastrada de regra `ISS_FORA_DO_SIMPLES` que case com os campos informados;
   - senão, `!issNoSimples` da atividade resulta em `ATIVIDADE_SEM_ISS`;
   - senão, avaliam-se, nesta ordem, `ISS_NAO_INCIDE`, `ISENCAO_MUNICIPAL`, `ISS_RETIDO`;
   - senão, `PADRAO` (`COM_REDISTRIBUICAO`).
6. Se `SEM_REDISTRIBUICAO` e o par "sem" é nulo, usa-se o par "com" com o aviso `Par sem redistribuição do ISS ausente no anexo %s; aplicado o par com redistribuição, igual quando o ISS não passa do teto.`

`motivo` (316-322, função `escolhido`): `RESOLVIDA` versus `ANEXO_SEM_ALIQUOTA` conforme `par == null || par.pCBSSN == null` (só a CBS importa para o motivo). Nas regras 3 a 9 o `caminhoPar` é `anexo<ANEXO>` (par "com"/único) ou `anexo<ANEXO>/semRedistribuicaoISS` (quando o par "sem" existe), e é isso que compõe os ponteiros de VSN-004/006.

[revisado] Detalhes do par "sem": o par "sem redistribuição" só existe na linha da requisição se QUALQUER dos seus dois campos foi informado (`semInformado`, `SimplesNacionalNaoAssistidoService.java:110-114`); um par "sem" com só `pCBSSN` (sem `pIBSSN`) é um par existente com IBS nulo (então o IBS exigido gera VSN-006 em `.../semRedistribuicaoISS/pIBSSN`, executado). Quando o par "sem" falta, vale o par "com" com `parSemRedistribuicaoAusente = true`, `tipoAliquota` continua `SEM_REDISTRIBUICAO` e `caminhoPar` aponta o par "com"; o aviso do item é o texto da regra 6 (executado). Anexo IV também segue as regras 4 a 9 (`anexoComIss` = III, IV ou V; o anexo V na linha de teste não tem "sem").

Para cada situação (`situacao(regra, fatos, situacoes)`): primeira situação vigente (na ordem devolvida pelo repositório) da regra cujo `campo` tem em `fatos` exatamente o `valor` da linha. Os fatos são `CRT`, `regApIBSCBSSN`, `regApTribSN` da OPERAÇÃO (convertidos por `inteiro`) mais `tribISSQN`, `tpRetISSQN`, `tpBM` do item JÁ validados por `avaliarCamposIss` (inválidos ou desconsiderados ficam de fora). Executado (NFS-e, linha padrão): `tribISSQN=2` resulta em `ISS_NAO_INCIDE`; `tpBM=1` na atividade 12 resulta em `ISENCAO_MUNICIPAL`; `tpRetISSQN=2` resulta em `ISS_RETIDO`; atividade 08 resulta em `ATIVIDADE_SEM_ISS`; `regApIBSCBSSN=2` ou `regApTribSN=3` resulta em `ISS_FORA_DO_SIMPLES`; `impedimentoSublimite=true` resulta em `ISS_FORA_DO_SIMPLES` mesmo com regime `SN_PLENO` (e gera o aviso "diverge"); pelo código (não executado), `tpBM=1` junto de `tpRetISSQN=2` na atividade 12 resulta em `ISENCAO_MUNICIPAL` (a ordem das candidatas é NAO_INCIDE, ISENCAO, RETIDO; na atividade 07, `tpBM` é desconsiderado e vale `ISS_RETIDO`, executado).

Enum `MotivoResolucaoAliquota`: `RESOLVIDA`, `ATIVIDADE_SEM_ANEXO`, `ATIVIDADE_DESCONHECIDA`, `ANEXO_SEM_ALIQUOTA`, `ATIVIDADE_INADMISSIVEL_NO_DOCUMENTO`, `FATOR_R_AUSENTE`, `ITEM_NAO_IMPLEMENTADO`.

### 7.2 Campos de ISS: `avaliarCamposIss` (`EscolhaParAliquotasService.java:139-217`)

Erros VSN-036, 037, 038; avisos E0580, E0536, E0594. Na família CRT os três campos de ISS (`tribISSQN`, `tpRetISSQN`, `tpBM`) são IGNORADOS com aviso. [revisado] Textos literais de `avaliarCamposIss` (139-217; `%s`/`%d` conforme indicado). Avisos (vão em `resolucaoAliquotas.itens[].avisos`):
- vocabulário CRT, qualquer dos três campos informado (lista na ordem `tribISSQN, tpRetISSQN, tpBM`, unida por `, `): `%s desconsiderado(s): os campos do ISS só valem na NFS-e.` (retorna sem erros e sem os valores);
- NFS-e, `tpRetISSQN` informado e `tribISSQN` válido diferente de 1 (`%d`): `tpRetISSQN desconsiderado: não há retenção do ISS com tribISSQN %d (a NFS-e recusaria a combinação: regra E0580).`;
- NFS-e, `tpBM` informado e atividade sem `admiteBeneficioMunicipal` (`%s` = cAtivSN da atividade): `tpBM desconsiderado: a atividade %s não admite benefício municipal do ISS (regra E0536 da NFS-e: só os subitens 7.02 e 7.05, atividades 12 e 13).`;
- NFS-e, `tpBM`=1 com `tpRetISSQN` 2 ou 3 (`%d`): `tpBM 1 (isenção) com tpRetISSQN %d: combinação recusada pela NFS-e (regra E0594); vale a isenção municipal (par sem redistribuição).`
Erros de item (pointer `#/itens/{i}/{campo}`):
- VSN-036, valor informado fora de 1..4 ou não numérico: `A tributação do ISSQN (tribISSQN) deve ser 1, 2, 3 ou 4, recebido: '%s'.`; ausente com `issNoSimples`: `A tributação do ISSQN (tribISSQN) é obrigatória para a atividade %s, que tem ISS no Simples Nacional.`;
- VSN-037, fora de 1..3: `O tipo de retenção do ISSQN (tpRetISSQN) deve ser 1, 2 ou 3, recebido: '%s'.`; ausente com `issNoSimples` e `tribISSQN` = 1: `O tipo de retenção do ISSQN (tpRetISSQN) é obrigatório com tribISSQN = 1 na atividade %s, que tem ISS no Simples Nacional.`;
- VSN-038, fora de 1..4: `O tipo de benefício municipal (tpBM) deve ser 1, 2, 3 ou 4, recebido: '%s'.`
Ordem de avaliação: tribISSQN, tpRetISSQN, tpBM, e por fim o aviso E0594.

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
- Observação: a regra do endpoint clássico "(1,1) e (2,1) SOMENTE_RECEITA" colide com o escopo (tpRegime=1 é VSN-019, 5.1); no clássico esse caminho não é alcançado. [revisado] Executado: no nao-assistido, CRT=1 com `tpRegimeIBSCBS=1` NÃO é erro; devolve 200 com `oper.regimeApuracao` = `SOMENTE_RECEITA`, sem `resolucaoAliquotas`, `objetos[0].estadoItem` = `NAO_CALCULADO` com `motivoEstado.codigo` = `REGIME_SOMENTE_RECEITA` e `tribCalc` só com `vRBSNitem`, `tpRBSN`, `tpRBSNDescricao`, e `total` só com `vRBSNtot`. No clássico a mesma entrada é 422 VSN-019.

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

Antes de 2027-01-01 não há linha: VSN-025. A União NÃO usa esta tabela. [revisado] Na prática o VSN-025 nunca é emitido para NF-e/NFC-e/NFS-e: antes de 2027-01-01 o `tpDoc` nem é suportado, então o erro que aparece é VSN-015 (`Tipo de documento não suportado ... recebido: '55'.`, executado com `data` 2026-12-31 e `tpDoc` 55, HTTP 422), e a validação de `tpDoc` corta o fluxo antes da busca do fator. Valores conferidos em execução: 2027 usa f = 0.00 (resultado idêntico à alíquota original), 2029-06-01 usa 0.10, 2030-01-01 usa 0.20, 2033-03-03 usa 1.00 (CRT=2: `pCBSSN` = `0.00`).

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
| 09 | 9 | V | III | não |
| 10 | 10 | III | (nulo) | não |
| 11 | 11 | III | (nulo) | não |
| 12 | 12 | III | (nulo) | não |
| 13 | 13 | IV | (nulo) | não |
| 14 | 14 | IV | (nulo) | não |
| 90 | 15 | (nulo) | (nulo) | sim |

[revisado] Atividade 09, anexos: a migração V0049 (`INSERT`, colunas `ATSN_ANEXO_SEM_FATOR_R`, `ATSN_ANEXO_COM_FATOR_R`) grava `III` em "sem fator R" e `V` em "com fator R"; porém o serviço Java em execução (banco V0073, posterior ao código-fonte recebido, que só tem migrações até V0059) devolve, em `GET /api/calculadora/simples-nacional/atividades/09?data=2027-03-15`, `"anexoSemFatorR":"V","anexoComFatorR":"III"`. Isso coincide com o Javadoc de `DerivacaoAnexosSimples.derivar` (linhas 50-52: "Na carga oficial a atividade 09 tem anexoSemFatorR = V e anexoComFatorR = III") e com a regra de negócio (fator r igual ou superior a 28% leva ao Anexo III). Ou seja, o banco final TROCOU as colunas depois da V0049 (migração V0060 a V0073, fora do código recebido). O porte DEVE usar o `.db` final e NÃO a V0049. Confirmado também no nao-assistido: com `fatorR=true` o item 09 resolve `anexoAplicado` = `III` (alíquotas do anexoIII) e com `fatorR=false` resolve `V`; sem `fatorR`, VSN-040. Resposta real completa da atividade 09: `{"codigo":"09","ordem":9,"descricao":"Prestação de serviços — Sujeitos ao Fator \"R\"","anexoSemFatorR":"V","anexoComFatorR":"III","sujeitaFatorR":true,"rotuloAnexo":"III ou V","rotuloCurtoAnexo":"III ou V","disponivel":true,"anexosFaltantes":[],"modoFatorR":"OPCIONAL","tpDocsAdmissiveis":["91"]}`.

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

[revisado] Catálogo COMPLETO e literal: 51 entradas (VSN-000, VSN-001 a 007, 010 a 051, 999). VSN-008 e VSN-009 estão aposentados e NÃO existem (GET erros devolve 404). Para cada entrada: código (`getCode`), nome do enum, `titulo` e `descricao`, transcritos do Java (concatenações de literais já unidas; aspas duplas internas aparecem como `"`; acentos em UTF-8). Verificação: oito entradas (VSN-000, 001, 024, 029, 040, 041, 051, 999) foram comparadas, campo a campo, com `GET .../erros?codigo=...` no serviço real e batem 100%. `fromCodigo` está em `CodigoValidacaoSimples.java:231-236` (busca exata, case-sensitive: `vsn-001` dá 404; nulo dá vazio). A resposta do GET erros usa `titulo`/`descricao` do enum e o `codigo` ecoado da requisição (`SimplesNacionalErroService.java:22-28`).

Observação: VSN-028 e VSN-029 (niContribuinte / alíquotas indisponíveis) pertencem ao cálculo ASSISTIDO, que não existe neste código-fonte; ficam no catálogo mas nenhum endpoint coberto os emite. O Javadoc da classe é nota de manutenção, não contrato.

- `VSN-001` (`BASE_AUSENTE`)
  - titulo: `Base de cálculo do Simples ausente`
  - descricao: `A base de cálculo do Simples Nacional é obrigatória e não foi informada.`
- `VSN-002` (`BASE_INVALIDA`)
  - titulo: `Base de cálculo do Simples inválida (negativa/fora do formato)`
  - descricao: `A base de cálculo informada é negativa ou não está no formato 13v2 (até 13 dígitos inteiros e até 2 casas decimais, sem notação científica).`
- `VSN-003` (`IS_INVALIDO`)
  - titulo: `Valor do Imposto Seletivo inválido (negativo/fora do formato)`
  - descricao: `O valor do Imposto Seletivo (vIS) informado é negativo ou não está no formato 13v2 (até 13 dígitos inteiros e até 2 casas decimais, sem notação científica).`
- `VSN-004` (`ALIQUOTA_CBS_AUSENTE`)
  - titulo: `Alíquota pCBSSN ausente`
  - descricao: `A alíquota efetiva de CBS do Simples Nacional (pCBSSN) é exigida para o cálculo do item e não foi informada.`
- `VSN-005` (`ALIQUOTA_CBS_INVALIDA`)
  - titulo: `Alíquota pCBSSN inválida (negativa/fora do formato)`
  - descricao: `A alíquota efetiva de CBS do Simples Nacional (pCBSSN) informada é negativa ou não está no formato aceito (até 3 dígitos inteiros e até 34 casas decimais, sem notação científica).`
- `VSN-006` (`ALIQUOTA_IBS_AUSENTE`)
  - titulo: `Alíquota pIBSSN ausente`
  - descricao: `A alíquota efetiva de IBS do Simples Nacional (pIBSSN) é exigida para o cálculo do item e não foi informada.`
- `VSN-007` (`ALIQUOTA_IBS_INVALIDA`)
  - titulo: `Alíquota pIBSSN inválida (negativa/fora do formato)`
  - descricao: `A alíquota efetiva de IBS do Simples Nacional (pIBSSN) informada é negativa ou não está no formato aceito (até 3 dígitos inteiros e até 34 casas decimais, sem notação científica).`
- `VSN-010` (`NUMERO_AUSENTE`)
  - titulo: `Número do item ausente`
  - descricao: `O número (identificador) do item é obrigatório e não foi informado.`
- `VSN-011` (`ITENS_VAZIOS`)
  - titulo: `Lista de itens vazia`
  - descricao: `A lista de itens da operação é obrigatória e não pode estar vazia.`
- `VSN-012` (`DATA_INVALIDA`)
  - titulo: `Data do fato gerador ausente/inválida`
  - descricao: `A data do fato gerador é obrigatória e deve estar no formato de data (YYYY-MM-DD).`
- `VSN-013` (`DADO_GLOBAL_AUSENTE`)
  - titulo: `Dado global obrigatório ausente`
  - descricao: `Um campo global obrigatório da operação (id ou versao) não foi informado.`
- `VSN-014` (`TPDOC_AUSENTE`)
  - titulo: `Tipo de documento fiscal (tpDoc) ausente`
  - descricao: `O tipo de documento fiscal (tpDoc) é obrigatório e não foi informado.`
- `VSN-015` (`TPDOC_NAO_SUPORTADO`)
  - titulo: `Tipo de documento fiscal (tpDoc) não suportado`
  - descricao: `O tipo de documento fiscal (tpDoc) informado não está habilitado para o cálculo do Simples Nacional na data do fato gerador. A habilitação de documentos é parametrizada em banco de dados (tabela de tipos de DFe do cálculo do Simples), conforme as NTs publicadas.`
- `VSN-016` (`CRT_INVALIDO`)
  - titulo: `Código de Regime Tributário (CRT) ausente/inválido`
  - descricao: `O Código de Regime Tributário (CRT) é obrigatório e deve ser 1, 2, 3 ou 4.`
- `VSN-017` (`TPREGIMEIBSCBS_INVALIDO`)
  - titulo: `Tipo de regime do IBS/CBS (tpRegimeIBSCBS) inválido`
  - descricao: `O tipo de regime de apuração do IBS/CBS (tpRegimeIBSCBS), quando informado, deve ser 1 ou 2.`
- `VSN-018` (`TPREGIMEIBSCBS_INCOMPATIVEL`)
  - titulo: `tpRegimeIBSCBS incompatível com o CRT`
  - descricao: `A combinação de CRT e tpRegimeIBSCBS informada é incoerente (regras C21a-10/20/30 da NT 2026.005): CRT 1, 2 ou 4 não admite tpRegimeIBSCBS=2; CRT 3 não admite tpRegimeIBSCBS=1; CRT 4 não admite tpRegimeIBSCBS algum.`
- `VSN-019` (`OPERACAO_FORA_ESCOPO`)
  - titulo: `Operação fora do escopo do cálculo do Simples Nacional`
  - descricao: `A operação não é calculada por este endpoint: optante pelo regime regular do IBS/CBS (tpRegimeIBSCBS=1), MEI (CRT=4) ou regime normal puro (CRT=3 sem tpRegimeIBSCBS=2).`
- `VSN-020` (`CCLASSTRIB_AUSENTE`)
  - titulo: `Código de Classificação Tributária (cClassTrib) ausente`
  - descricao: `O código de classificação tributária do IBS/CBS (cClassTrib) é obrigatório e não foi informado.`
- `VSN-021` (`CCLASSTRIB_DESCONHECIDO`)
  - titulo: `cClassTrib desconhecido ou fora de vigência`
  - descricao: `O cClassTrib informado não existe ou não está vigente na data do fato gerador: o Tipo de Receita Bruta do Simples Nacional (tpRBSN) não pôde ser determinado.`
- `VSN-022` (`CCLASSTRIB_INCOMPATIVEL_TPDOC`)
  - titulo: `cClassTrib incompatível com o tpDoc`
  - descricao: `O cClassTrib informado não é admissível para o tipo de documento fiscal (tpDoc) da operação.`
- `VSN-023` (`CATIVSN_INCOMPATIVEL_CCLASSTRIB`)
  - titulo: `Código de Atividade do Simples Nacional incompatível com cClassTrib`
  - descricao: `O código de atividade cAtivSN='90' (Operações não Tributáveis) é incompatível com cClassTrib cujo tpRBSN esteja entre 1 e 5 (regra UB14-90 da NT 2026.005).`
- `VSN-024` (`TPENTEGOV_INVALIDO`)
  - titulo: `Tipo de ente governamental (tpEnteGov) inválido`
  - descricao: `O tipo de ente governamental (tpEnteGov), quando informado, deve ser 1 (União), 2 (Estado), 3 (Distrito Federal) ou 4 (Município). O campo é da operação — espelha a tag gCompraGov/tpEnteGov da identificação da nota (grupo B/ide do leiaute do DF-e) — e sua invalidade rejeita a operação inteira.`
- `VSN-025` (`COMPRA_GOV_SEM_VIGENCIA`)
  - titulo: `Parametrização de compra governamental indisponível para a data`
  - descricao: `A data do fato gerador está fora de todas as vigências do parâmetro de transição de alíquotas de compra governamental do Simples Nacional (NT 2026.005, seção 5.3.3; arts. 372 e 473 da LC 214/2025). Como o tpEnteGov é dado da operação, a falha rejeita a operação inteira.`
- `VSN-026` (`PARAMETRIZACAO_INDISPONIVEL`)
  - titulo: `Parametrização do cálculo do Simples Nacional indisponível para a data`
  - descricao: `Não há linha vigente, na data do fato gerador, em uma tabela de parametrização do cálculo do Simples Nacional (efeito do tipo de receita bruta ou matriz de regime de apuração). O cálculo nunca assume comportamento implícito: a parametrização deve ser corrigida por script de migração.`
- `VSN-027` (`CCLASSTRIB_NAO_IMPLEMENTADO`)
  - titulo: `cClassTrib sem tratamento implementado no cálculo do Simples Nacional`
  - descricao: `A classificação tributária (cClassTrib) informada está vinculada, na data do fato gerador, a tratamento tributário marcado como ainda não implementado na Calculadora (indicador de ajuste do tratamento tributário). O item é reportado com o estado NAO_IMPLEMENTADO, sem cálculo e fora dos totais; a funcionalidade está prevista no roadmap e será disponibilizada em versão futura.`
- `VSN-028` (`NI_CONTRIBUINTE_INVALIDO`)
  - titulo: `Identificação do contribuinte (niContribuinte) ausente ou inválida`
  - descricao: `A identificação do contribuinte emitente (niContribuinte) é obrigatória no cálculo assistido e deve ser um CNPJ alfanumérico válido: 14 caracteres (12 caracteres [A-Z0-9] e 2 dígitos verificadores), aceito com ou sem máscara. É por ela e pelo período de apuração da data do fato gerador que as alíquotas efetivas são obtidas na Tabela de Alíquotas Efetivas do Simples Nacional (NT 2026.005, seção 5.3.3). A falha rejeita a operação inteira.`
- `VSN-029` (`ALIQUOTAS_EFETIVAS_INDISPONIVEIS`)
  - titulo: `Alíquotas efetivas do Simples Nacional indisponíveis para o contribuinte no período de apuração`
  - descricao: `Não há registro na Tabela de Alíquotas Efetivas do Simples Nacional para o contribuinte (niContribuinte) no período de apuração (AAAAMM) derivado da data do fato gerador. Sem as alíquotas efetivas o cálculo assistido não pode ser realizado; a operação inteira é rejeitada. Alternativa: o endpoint clássico, informando as alíquotas por item.`
- `VSN-030` (`OPSIMPNAC_INVALIDO`)
  - titulo: `Situação perante o Simples Nacional (opSimpNac) ausente ou inválida`
  - descricao: `Na NFS-e, a situação do prestador perante o Simples Nacional (opSimpNac, DPS prest/regTrib) é obrigatória e deve ser 1 (não optante), 2 (MEI), 3 (ME/EPP) ou 4 (opção pendente).`
- `VSN-031` (`REGAPIBSCBSSN_INVALIDO`)
  - titulo: `Regime de apuração do IBS e da CBS no Simples (regApIBSCBSSN) incoerente ou inválido`
  - descricao: `O regApIBSCBSSN (DPS prest/regTrib) deve ser 1 (IBS e CBS pelo Simples), 2 (CBS pelo Simples e IBS pelo regime regular) ou 3 (os dois pelo regime regular). É obrigatório com opSimpNac 3 ou 4 (regra 313 da NFS-e) e não pode ser informado com opSimpNac 1 ou 2.`
- `VSN-032` (`REGAPTRIBSN_INVALIDO`)
  - titulo: `Regime de apuração dos tributos no Simples (regApTribSN) incoerente ou inválido`
  - descricao: `O regApTribSN (DPS prest/regTrib) deve ser 1 (tributos federais e ISS pelo Simples), 2 (federais pelo Simples e ISS fora dele) ou 3 (federais e ISS fora). É obrigatório com opSimpNac 3 ou 4 (regra E0166, estendida pela NT 009) e não pode ser informado com opSimpNac 1 ou 2 (E0162).`
- `VSN-033` (`CAMPO_REGIME_PROIBIDO`)
  - titulo: `Campo de regime não pertence ao documento`
  - descricao: `O regime do emitente é informado no vocabulário do próprio documento: CRT e tpRegimeIBSCBS nos documentos com CRT (NF-e, NFC-e, CT-e, CT-e OS, BP-e, BP-e TM e NFCom); opSimpNac, regApIBSCBSSN e regApTribSN na NFS-e. Campo do outro vocabulário não pode ser informado.`
- `VSN-034` (`QUANTIDADE_ITENS_INVALIDA`)
  - titulo: `Número de itens não admitido pelo documento`
  - descricao: `O documento admite um número máximo de itens (parametrizado em banco). A NFS-e tem exatamente 1 item: a DPS tem um só serviço, com um cTribNac e um cClassTrib.`
- `VSN-035` (`IS_NAO_ADMITIDO`)
  - titulo: `Imposto Seletivo não admitido pelo documento`
  - descricao: `O documento não tem Imposto Seletivo (NFS-e): o valorImpostoSeletivo deve estar ausente ou ser zero.`
- `VSN-036` (`TRIBISSQN_INVALIDO`)
  - titulo: `Tributação do ISSQN (tribISSQN) ausente ou inválida`
  - descricao: `Na NFS-e, a tributação do ISSQN (tribISSQN) é obrigatória quando a atividade tem ISS no Simples e o regime calcula tributos, e deve ser 1 (operação tributável), 2 (imunidade), 3 (exportação de serviço) ou 4 (não incidência).`
- `VSN-037` (`TPRETISSQN_INVALIDO`)
  - titulo: `Retenção do ISSQN (tpRetISSQN) ausente ou inválida`
  - descricao: `Na NFS-e, o tipo de retenção do ISSQN (tpRetISSQN) é obrigatório quando tribISSQN = 1, nas atividades com ISS no Simples, e deve ser 1 (não retido), 2 (retido pelo tomador) ou 3 (retido pelo intermediário).`
- `VSN-038` (`TPBM_INVALIDO`)
  - titulo: `Tipo de benefício municipal (tpBM) inválido`
  - descricao: `Na NFS-e, o tipo de benefício municipal do ISS (tpBM), quando informado, deve ser 1 (isenção), 2 (redução da base em %), 3 (redução da base em R$) ou 4 (alíquota diferenciada). Ausente = sem benefício municipal.`
- `VSN-039` (`ALIQUOTAS_EFETIVAS_AUSENTES`)
  - titulo: `Alíquotas efetivas do contribuinte (aliquotasEfetivas) ausentes`
  - descricao: `No cálculo não assistido, a linha de alíquotas efetivas do contribuinte no período (aliquotasEfetivas) é obrigatória, exceto quando o regime não calcula tributos (SOMENTE_RECEITA). A falha rejeita a operação inteira.`
- `VSN-040` (`FATOR_R_AUSENTE`)
  - titulo: `Fator "r" (fatorR) ausente`
  - descricao: `O fatorR da linha de alíquotas é exigido quando o item tem atividade sujeita ao fator "r" (a 09): é ele que decide entre o Anexo III (fator r igual ou superior a 28%) e o Anexo V.`
- `VSN-041` (`NCM_NBS_SIMULTANEOS`)
  - titulo: `NCM e NBS simultâneos`
  - descricao: `Informe NCM ou NBS, nunca ambos.`
- `VSN-042` (`NCM_INCOMPLETO`)
  - titulo: `NCM incompleto`
  - descricao: `A classificação tributária exige um NCM completo com 8 caracteres.`
- `VSN-043` (`NBS_INCOMPLETO`)
  - titulo: `NBS incompleto`
  - descricao: `A classificação tributária exige um NBS completo com 9 caracteres.`
- `VSN-044` (`NOMENCLATURA_OBRIGATORIA`)
  - titulo: `Nomenclatura obrigatória`
  - descricao: `Informe NCM ou NBS completo conforme exigido pela classificação tributária.`
- `VSN-045` (`NOMENCLATURA_INCOMPATIVEL`)
  - titulo: `Nomenclatura incompatível com o documento`
  - descricao: `A nomenclatura informada é incompatível com o tipo de documento fiscal ou a classificação tributária.`
- `VSN-046` (`NOMENCLATURA_NAO_PERMITIDA`)
  - titulo: `Nomenclatura não permitida`
  - descricao: `A nomenclatura informada não é permitida para o tipo de documento fiscal.`
- `VSN-047` (`NCM_NAO_APLICAVEL`)
  - titulo: `NCM não aplicável`
  - descricao: `O NCM informado não está vinculado à classificação tributária.`
- `VSN-048` (`NBS_NAO_APLICAVEL`)
  - titulo: `NBS não aplicável`
  - descricao: `O NBS informado não está vinculado à classificação tributária.`
- `VSN-049` (`NCM_NAO_ENCONTRADO`)
  - titulo: `NCM desconhecido`
  - descricao: `O NCM informado não existe ou não está vigente na data.`
- `VSN-050` (`NBS_NAO_ENCONTRADO`)
  - titulo: `NBS desconhecido`
  - descricao: `O NBS informado não existe ou não está vigente na data.`
- `VSN-051` (`NOMENCLATURA_FORMATO_INVALIDO`)
  - titulo: `Formato de nomenclatura inválido`
  - descricao: `NCM deve conter 8 ou NBS deve conter 9 dígitos ASCII, sem espaços ou símbolos.`
- `VSN-000` (`DESCONHECIDO`)
  - titulo: `Erro de validação não categorizado`
  - descricao: `O tipo de validação aplicado não possui uma categoria específica.`
- `VSN-999` (`FALHA_TECNICA`)
  - titulo: `Falha técnica no cálculo do item`
  - descricao: `Ocorreu uma falha técnica inesperada durante o cálculo do item.`

### 11.2 `ErroDetalhe` (`S/shared/exceptionhandler/dto/ErroDetalhe.java:27`), NON_NULL

Campos, nesta ordem: `type`, `title`, `code`, `pointer`, `detail`.

- `type` = `{scheme}://{host}/calculadora/observabilidade/simples-nacional/erros?codigo=VSN-xxx` (`ErroGlobalSimples.de`, 21-25; `HttpUtils.getBaseURL` = `scheme://host`, SEM porta e SEM context-path, `HttpUtils.java:19-25`).
- `title` = título do código no catálogo; `code` = `VSN-xxx`.
- `pointer` = `#/campo` (RFC 6901); para itens `#/itens/{index}/{campo}`.
- `detail`: mensagem específica do erro.

### 11.3 Formato dos erros HTTP (422, 400, 404, 405, 415, 500)

[revisado] Seção reescrita a partir de execuções reais contra o serviço Java. Todos os corpos de erro têm `Content-Type: application/problem+json`. O Jackson emite os campos de `ProblemDetail` nesta ORDEM FIXA, confirmada em todas as respostas capturadas: `type`, `title`, `status`, `detail`, `instance`, `timestamp` (quando existe), `errors` (quando existe). `instance` é o caminho da requisição com context-path, sem query string (ex.: `/api/calculadora/observabilidade/simples-nacional`). `type` de erros "de catálogo" de requisição usa `{scheme}://{host}/errors/{slug}` (SEM porta e SEM `/api`; no teste interno o host é `rtc-simples`, o do `Host` da chamada); `about:blank` onde indicado.

#### 11.3.1 HTTP 422 (`ErrosCalculoException`; `ApiExceptionHandler.java:154-169`)

`ProblemDetail.forStatus(422)` com `type` = `about:blank`, `title` = `Erros no processamento do cálculo do Simples Nacional`, `detail` = `O cálculo contém %d erro(s).` (quantidade de itens em `errors`), `timestamp` (Instant) e `errors` (lista de `ErroDetalhe`, ordem de emissão). Corpo real (corpo `{}` no clássico, truncado a dois erros):

```json
{"type":"about:blank","title":"Erros no processamento do cálculo do Simples Nacional","status":422,"detail":"O cálculo contém 6 erro(s).","instance":"/api/calculadora/observabilidade/simples-nacional","timestamp":"2026-12-18T16:50:26.557843333Z","errors":[{"type":"http://rtc-simples/calculadora/observabilidade/simples-nacional/erros?codigo=VSN-013","title":"Dado global obrigatório ausente","code":"VSN-013","pointer":"#/id","detail":"O identificador da operação (id) é obrigatório."},{"type":"http://rtc-simples/calculadora/observabilidade/simples-nacional/erros?codigo=VSN-013","title":"Dado global obrigatório ausente","code":"VSN-013","pointer":"#/versao","detail":"A versão do payload (versao) é obrigatória."}]}
```

Cada `ErroDetalhe` global tem a ordem `type`, `title`, `code`, `pointer`, `detail` (o `type` é `{scheme}://{host}/calculadora/observabilidade/simples-nacional/erros?codigo=VSN-xxx`; ver 11.2). Os cabeçalhos `X-CALC-*` NÃO acompanham o 422.

#### 11.3.2 HTTP 400 de requisição (`ApiExceptionHandler`)

`createProblem` (178-185): `type` e `title` vêm de `ProblemType` (tabela abaixo), `status` 400, `detail` = mensagem da exceção (ou a montada pelo handler), `instance`, `timestamp`. Tipos (`ProblemType.java:25-38`; URI = `{scheme}://{host}/errors/{path}`):

| Exceção | `title` | `path` |
|---|---|---|
| `HttpMessageNotReadableException` | `Mensagem incompreensível` | `mensagem-incompreensivel` |
| `MethodArgumentTypeMismatchException` | `Tipo de argumento inválido` | `tipo-argumento-invalido` |
| `MissingServletRequestParameterException` | `Parâmetro obrigatório ausente` | `parametro-obrigatorio-ausente` |
| `MethodArgumentNotValidException` | `Campos inválidos.` | `campos-invalidos` (sem uso nos endpoints cobertos, não há `@Valid`) |
| qualquer outra | `Erro de sistema não previsto` | `erro-de-sistema-nao-previsto` |

Capturas reais:

- JSON truncado (`{"id":`): `{"type":"http://rtc-simples/errors/mensagem-incompreensivel","title":"Mensagem incompreensível","status":400,"detail":"JSON parse error: Unexpected end-of-input within/between Object entries","instance":"/api/calculadora/observabilidade/simples-nacional","timestamp":"..."}`. O `detail` é `ex.getLocalizedMessage()` do Spring/Jackson (texto da biblioteca; o porte não consegue reproduzi-lo literalmente em todos os casos; tratar como não contratual, manter apenas `type`, `title`, `status`).
- Corpo `[]` onde se espera objeto: mesmo `type`/`title`; `detail` = texto de biblioteca começando por `JSON parse error: Cannot deserialize value of type ... OperacaoSimplesInput ... from Array value (token JsonToken.START_ARRAY)` (não contratual).
- POST sem corpo: mesmo `type`/`title`; `detail` = `Required request body is missing: public org.springframework.http.ResponseEntity<...ObservabilidadeSimplesDomain> br.gov.serpro.rtc.api.simplesnacional.controller.SimplesNacionalController.calcularTributosSimplesNacional(br.gov.serpro.rtc.api.simplesnacional.model.input.OperacaoSimplesInput)` (texto interno do Spring; não contratual).
- Parâmetro obrigatório ausente (`data` em atividades; `codigo` em erros): `{"type":"http://rtc-simples/errors/parametro-obrigatorio-ausente","title":"Parâmetro obrigatório ausente","status":400,"detail":"O parâmetro obrigatório 'data' (LocalDate) não foi informado.","instance":"/api/calculadora/simples-nacional/atividades","timestamp":"...","errors":[{"title":"Parâmetro obrigatório ausente","pointer":"#/data","detail":"O parâmetro obrigatório 'data' (LocalDate) não foi informado."}]}`. Formato do `detail`: `O parâmetro obrigatório '%s' (%s) não foi informado.` com nome e tipo Java do parâmetro (`LocalDate` para `data`, `String` para `codigo`). Esses `ErroDetalhe` genéricos NÃO têm `type` nem `code` (NON_NULL): ordem `title`, `pointer`, `detail`.
- Tipo inválido (`data=15/03/2027`): `{"type":"http://rtc-simples/errors/tipo-argumento-invalido","title":"Tipo de argumento inválido","status":400,"detail":"Parâmetro inválido [data: 15/03/2027] ","instance":"/api/calculadora/simples-nacional/atividades","timestamp":"...","errors":[{"title":"Tipo de argumento inválido","pointer":"#/data","detail":"Parâmetro inválido [data: 15/03/2027]"}]}`. Atenção: o `detail` de nível superior TERMINA com um espaço (`String.format("Parâmetro inválido [%s: %s] ", ...)`), enquanto o `detail` dentro de `errors[]` é o mesmo texto com `trim()`.
- `ResponseStatusException` 400 (atividades: `anexos`, `tpDoc`, `cClassTrib`): tratamento padrão do Spring, SEM `errors`, SEM `timestamp`: `{"type":"about:blank","title":"Bad Request","status":400,"detail":"Anexo inválido: 'iii'. Valores aceitos: I, II, III, IV, V.","instance":"/api/calculadora/simples-nacional/atividades"}`. Outros `detail` reais: `Tipo de documento fiscal inválido: 'abc'. Informe o valor numérico da coluna TPDF_TIPO da TIPO_DFE (ex.: 55, 65, 91).`; `Tipo de documento fiscal desconhecido: '999'. Não há linha na TIPO_DFE com TPDF_TIPO correspondente.`; `Código de classificação tributária desconhecido ou fora de vigência: '999999'. Informe um cClassTrib do grupo da CBS vigente na data de referência.`; e o texto sem exemplo real, de `AtividadeSimplesService.java:208-210`: `Não há parametrização de efeito vigente para o tipo de receita bruta tpRBSN=%d do cClassTrib '%s' na data de referência.`

#### 11.3.3 Outros status (padrão do Spring)

Sem `timestamp` nem `errors`, `type` = `about:blank` (preenchido por `handleExceptionInternal`, linhas 74-76), `title` = frase HTTP:

- 404 de rota inexistente: `{"type":"about:blank","title":"Not Found","status":404,"detail":"No static resource calculadora/xyz.","instance":"/api/calculadora/xyz"}`.
- 405: `{"type":"about:blank","title":"Method Not Allowed","status":405,"detail":"Method 'GET' is not supported.","instance":"/api/calculadora/observabilidade/simples-nacional"}`.
- 415: `{"type":"about:blank","title":"Unsupported Media Type","status":415,"detail":"Content-Type 'text/plain' is not supported.","instance":"..."}`.

Não confundir: o 404 de `GET .../erros` e de `GET .../atividades/{codigo}` inexistentes tem corpo VAZIO (`ResponseEntity.notFound().build()`), sem `Content-Type`.

#### 11.3.4 HTTP 500 (`handleGenericException`, `ApiExceptionHandler.java:171-176`)

Forma derivada do código, não provocada em execução: `createProblem(ex, 500)` com `type` = `{scheme}://{host}/errors/erro-de-sistema-nao-previsto`, `title` = `Erro de sistema não previsto`, `status` 500, `detail` = `ex.getMessage()` (pode ser nulo e então omitido), `instance`, `timestamp`; sem `errors`. Exemplo de causa: `VERSAO_BASE_DADO` vazia em `/versao` (`IllegalStateException`). Falhas dentro do processamento de UM item NÃO chegam aqui: viram `FALHA_TECNICA`/VSN-999 no 200 (seção 5.3).

### 11.4 Erros por item

Erros por item NÃO geram 422: voltam em HTTP 200 dentro de `objetos[].erros` (itens `INCONSISTENCIA_ENTRADA`, `NAO_IMPLEMENTADO`, `FALHA_TECNICA`), com a mesma estrutura de `ErroDetalhe`.

### 11.5 GET erros (`SimplesNacionalErroService.buscarPorCodigo`, 22-28)

`GET .../erros?codigo=VSN-027`: 200 com `{ "codigo", "titulo", "descricao" }` (record `ErroDescricaoSimples(codigo, titulo, descricao)`); código desconhecido ou aposentado: 404 sem corpo. Parâmetro `codigo` ausente: 400 com o corpo de parâmetro obrigatório ausente da seção 11.3.2 (`detail` = `O parâmetro obrigatório 'codigo' (String) não foi informado.`, pointer `#/codigo`). [revisado] Executado: `codigo=VSN-008` e `codigo=vsn-001` dão 404 de corpo vazio; `codigo=VSN-018` dá 200 `{"codigo":"VSN-018","titulo":"tpRegimeIBSCBS incompatível com o CRT","descricao":"A combinação de CRT e tpRegimeIBSCBS informada é incoerente (regras C21a-10/20/30 da NT 2026.005): CRT 1, 2 ou 4 não admite tpRegimeIBSCBS=2; CRT 3 não admite tpRegimeIBSCBS=1; CRT 4 não admite tpRegimeIBSCBS algum."}` (ordem `codigo`, `titulo`, `descricao`; sem cabeçalhos X-CALC).

### 11.6 Mensagens (`detail`) dos erros globais 422

[revisado] Textos literais e pointers dos erros globais (HTTP 422). `%s`, `%d` são `String.format`. Clássico: `SimplesNacionalObservabilidadeService`; nao-assistido: `CalculoSimplesUnificadoService` e `SimplesNacionalNaoAssistidoService.FonteRequisicao`. Mensagens iguais nos dois endpoints quando não indicado.

| Código | pointer | detail |
|---|---|---|
| VSN-013 | `#/id` | `O identificador da operação (id) é obrigatório.` |
| VSN-013 | `#/versao` | `A versão do payload (versao) é obrigatória.` |
| VSN-012 | `#/data` | ausente: `A data do fato gerador é obrigatória.`; inválida: `Data inválida, recebido: '%s' (esperado YYYY-MM-DD).` |
| VSN-014 | `#/tpDoc` | `O tipo de documento fiscal (tpDoc) é obrigatório e não foi informado.` |
| VSN-015 | `#/tpDoc` | não numérico, ou não habilitado na data: `Tipo de documento não suportado pelo cálculo do Simples Nacional, recebido: '%s'.` (`%s` = valor original); sem tratamento: `Tipo de documento fiscal (tpDoc) de código %d ainda não possui tratamento implementado no cálculo do Simples Nacional.` (`%d` = inteiro já convertido) |
| VSN-016 | `#/CRT` | `O Código de Regime Tributário (CRT) é obrigatório e deve ser 1, 2, 3 ou 4, recebido: '%s'.` (`%s` = valor original; ausente imprime `null`) |
| VSN-017 | `#/tpRegimeIBSCBS` | `Tipo de regime de apuração do IBS/CBS inválido, recebido: '%s' (esperado 1 ou 2).` |
| VSN-018 | `#/tpRegimeIBSCBS` | CRT=4: clássico `CRT=4 (MEI) não admite tpRegimeIBSCBS algum (regra C21a-30 da NT 2026.005).`; nao-assistido, com tpRegime 2: `CRT=4 (MEI) não admite tpRegimeIBSCBS algum (regras C21a-10 e C21a-30 da NT 2026.005).` e com tpRegime 1: o texto do clássico; CRT 1 ou 2 com regime 2: `CRT=%d não admite tpRegimeIBSCBS=2 (regra C21a-10 da NT 2026.005).`; CRT=3 com regime 1: `CRT=3 não admite tpRegimeIBSCBS=1 (regra C21a-20 da NT 2026.005).` |
| VSN-019 (clássico) | `#/CRT` ou `#/tpRegimeIBSCBS` | CRT=4: `Operação fora do escopo do cálculo do Simples Nacional: MEI (CRT=4) está fora do Evento de Tributação do Simples Nacional.`; regime 1: `Operação fora do escopo do cálculo do Simples Nacional: optante pelo regime regular do IBS/CBS (tpRegimeIBSCBS=1) tem a tributação calculada pelo regime regular, não por este endpoint.`; CRT=3 sem regime: `Operação fora do escopo do cálculo do Simples Nacional: CRT=3 sem tpRegimeIBSCBS=2 (regime normal puro) não é Simples Nacional.` |
| VSN-019 (nao-assistido, `erroForaDoEscopo` 588-613) | `#/opSimpNac` (NFS-e) ou `#/CRT` | prefixo `Operação fora do escopo do cálculo do Simples Nacional: ` + motivo + `.`; motivos NFS-e: `prestador não optante pelo Simples Nacional (opSimpNac=1)`, `MEI (opSimpNac=2) está fora do cálculo do IBS e da CBS pelo Simples Nacional`, ou `não há enquadramento vigente na data '%s' para opSimpNac=%d e regApIBSCBSSN=%d`; motivos CRT: `MEI (CRT=4) está fora do Evento de Tributação do Simples Nacional`, `CRT=3 sem tpRegimeIBSCBS=2 (regime normal puro) não é Simples Nacional`, ou `não há enquadramento vigente na data '%s' para CRT=%d[, tpRegimeIBSCBS=%d]`. Esta é a ÚNICA ocorrência (acontece depois da validação global, e sozinha); no nao-assistido CRT=4 sem tpRegimeIBSCBS dá só este erro |
| VSN-024 | `#/tpEnteGov` | `Tipo de ente governamental inválido, recebido: '%s' (esperado 1, 2, 3 ou 4).` |
| VSN-025 | `#/tpEnteGov` | `Não há parametrização de transição de compra governamental vigente para a data '%s'.` (`%s` = `LocalDate`, `yyyy-MM-dd`) |
| VSN-026 (clássico) | `#/CRT` | `Não há parametrização de regime de apuração do Simples Nacional vigente para CRT=%s e tpRegimeIBSCBS=%s na data '%s'.` (valores originais, `null` quando ausentes) |
| VSN-011 | `#/itens` | `A lista de itens é obrigatória e não pode estar vazia.` |
| VSN-033 | `#/CRT`, `#/tpRegimeIBSCBS`, `#/opSimpNac`, `#/regApIBSCBSSN`, `#/regApTribSN` | `O campo %s não pertence ao vocabulário de regime do %s, recebido: '%s'.` com o segundo `%s` = `NFS-e` (campos CRT e tpRegimeIBSCBS) ou `documento com CRT` (campos opSimpNac, regApIBSCBSSN, regApTribSN) |
| VSN-030 | `#/opSimpNac` | `A situação perante o Simples Nacional (opSimpNac) é obrigatória na NFS-e e deve ser 1, 2, 3 ou 4, recebido: '%s'.` (retorno antecipado: os dois campos seguintes não são avaliados) |
| VSN-031 | `#/regApIBSCBSSN` | `O regApIBSCBSSN deve ser 1, 2 ou 3, recebido: '%s'.`; `O regApIBSCBSSN não pode ser informado com opSimpNac=%d (não optante ou MEI).`; `O regApIBSCBSSN é obrigatório com opSimpNac=%d (regra 313 da NFS-e).` |
| VSN-032 | `#/regApTribSN` | `O regApTribSN deve ser 1, 2 ou 3, recebido: '%s'.`; `O regApTribSN não pode ser informado com opSimpNac=%d (não optante ou MEI) (regra E0162 da NFS-e).`; `O regApTribSN é obrigatório com opSimpNac=%d (regra E0166 da NFS-e, estendida pela NT 009).` |
| VSN-034 | `#/itens` | `O documento %s admite %s, recebidos %d.` com `%s` = `tpDoc.trim()` e `exatamente 1 item` (máximo 1) ou `no máximo N itens` |
| VSN-039 | `#/aliquotasEfetivas` | `A linha de alíquotas efetivas do contribuinte (aliquotasEfetivas) é obrigatória no cálculo não assistido quando o regime calcula tributos.` |
| VSN-005 / VSN-007 | `#/aliquotasEfetivas/{anexoI..anexoV}/{pCBSSN,pIBSSN}` e `#/aliquotasEfetivas/{anexoIII,IV,V}/semRedistribuicaoISS/{pCBSSN,pIBSSN}` | negativo: `O valor não pode ser negativo, recebido: '%s'.`; fora do formato: `O valor não é um número decimal válido, recebido: '%s'. Informe até 3 dígitos inteiros e até 34 casas decimais, sem notação científica (ex.: 1.6839).` (VSN-005 para pCBSSN, VSN-007 para pIBSSN; acumula todos os erros de todos os anexos antes de lançar; ordem: anexoI, II, III, IV, V, cada um com pCBSSN antes de pIBSSN e `semRedistribuicaoISS` por último) |

Ordem de emissão no nao-assistido (`CalculoSimplesUnificadoService.java:140-150`): (1) `validarCamposGlobais`: `id`, `versao`, `data`, `tpEnteGov`, `itens`; (2) `validarDocumento`: `tpDoc`; (3) se o documento foi resolvido, `validarRegime` (campos proibidos do outro vocabulário e depois a validação do vocabulário) e `validarQuantidadeItens`. Conferido em execução (corpo `{}` no nao-assistido): `#/id`, `#/versao`, `#/data`, `#/itens`, `#/tpDoc`. Com NFS-e (tpDoc 91) e `CRT` informado, `opSimpNac=3` sem `regApIBSCBSSN`/`regApTribSN` e 2 itens: `#/CRT` (VSN-033, `O campo CRT não pertence ao vocabulário de regime do NFS-e, recebido: '1'.`), `#/regApIBSCBSSN` (VSN-031), `#/regApTribSN` (VSN-032), `#/itens` (VSN-034, `O documento 91 admite exatamente 1 item, recebidos 2.`). Só depois, com a validação limpa, vêm VSN-019 (enquadramento), VSN-025, e VSN-039/005/007 (`fonte.obter`).

---

## 12. Endpoints de atividades e versão

### 12.1 `GET /calculadora/simples-nacional/atividades` (`AtividadeSimplesController`)

Parâmetros de consulta:

- `data` (obrigatório, ISO `yyyy-MM-dd`); ausente ou mal formada: 400.
- `anexos` (opcional): lista (CSV ou parâmetro repetido). `converterAnexos` (131-150): `null` = sem filtro; lista vazia = nenhum anexo configurado; valor fora do domínio, ou em minúsculo, gera 400 via `ResponseStatusException` com a mensagem `Anexo inválido: '...'. Valores aceitos: I, II, III, IV, V.` (testes `deveRetornar400ComAnexoForaDoDominio` e `deveRetornar400ComAnexoMinusculo`).
- `tpDoc` (opcional): `validarTpDoc` (`AtividadeSimplesService`, 157-176): não numérico resulta em 400 (o `detail` contém o valor informado); numérico que não existe em `TIPO_DFE` resulta em 400.
- `cClassTrib` (opcional): inexistente ou fora de vigência na data: 400 (o `detail` contém o código; testes `deveRetornar400ParaCClassTribInexistente` e `...ForaDeVigenciaNaData`).

Resposta: lista JSON de `AtividadeSimplesDomain` (`.../AtividadeSimplesDomain.java:80-197`), vazia se a data é anterior à vigência (2027-01-01; teste `deveListarVazioParaDataAnteriorATodaVigencia`). Ordem das propriedades: `codigo`, `ordem`, `descricao`, `anexoSemFatorR`, `anexoComFatorR`, `sujeitaFatorR`, `rotuloAnexo`, `rotuloCurtoAnexo`, `disponivel`, `anexosFaltantes`, `modoFatorR`, `tpDocsAdmissiveis`, `admissivelNoDocumento` (NON_NULL), `compativelComClassTrib` (NON_NULL). Os demais campos são `ALWAYS`. Ordenação: `ORDER BY a.ordem ASC` (`AtividadeSimplesRepository`, linha 38).

`admissivelNoDocumento` só aparece com `tpDoc` informado; `compativelComClassTrib` só com `cClassTrib` informado. `resolverVedadoNaoTributavel` (193-211) trata a incompatibilidade entre atividade não tributável e tpRBSN com `vedadoNaoTributavel` (resulta em `compativelComClassTrib = false` e `disponivel = false` para o código 90 com `cClassTrib` como 000001). `toDomain`: `AtividadeSimplesService.java:246-270`: `disponivel = derivacao.disponivel() && admissivelNoDocumento != false && compativelComClassTrib != false`; `admissivelNoDocumento = tpDocsAdmissiveis.contains(tpDoc)` (só com `tpDoc`, que é normalizado por `String.valueOf(Integer.parseInt(trim))`, sem zeros à esquerda); `compativelComClassTrib = !(vedadoNaoTributavel && naoTributavel)` (só com `cClassTrib`). `tpDocsAdmissiveis`: lista de `TPDF_TIPO` (strings) dos vínculos vigentes na data, ordenada numericamente, vazia se não há vínculo.

[revisado] `DerivacaoAnexosSimples.derivar(anexoSemFatorR, anexoComFatorR, anexosConfigurados)` (`DerivacaoAnexosSimples.java:58-88`), regra COMPLETA:
1. Se `anexoComFatorR != null` e `anexoSemFatorR == null`: lança `IllegalStateException` (500 no endpoint): `Atividade inconsistente: anexoComFatorR (X) preenchido sem anexoSemFatorR. Não existe atividade "só com Fator R"; corrija o banco.`
2. `configurados` = `{I,II,III,IV,V}` se `anexos` ausente (`null`); o conjunto informado (possivelmente vazio) caso contrário.
3. `anexosPossiveis` = os elementos da lista canônica `[I, II, III, IV, V]` iguais a `anexoSemFatorR` ou `anexoComFatorR`, NA ORDEM CANÔNICA (não na ordem sem/com): para a atividade 09 (V sem, III com) é `[III, V]`.
4. `anexosFaltantes` = `anexosPossiveis` que não estão em `configurados` (mesma ordem canônica).
5. `disponivel` = `anexosPossiveis` vazio (atividade 90) OU algum possível está configurado.
6. `modoFatorR`: se `anexoComFatorR == null`: `NAO_APLICAVEL`; senão, se `configurados` contém `anexoComFatorR`: `OPCIONAL` quando contém também `anexoSemFatorR`, `OBRIGATORIO` caso contrário; senão `INDISPONIVEL`.
Enum `ModoFatorR` (valores serializados pelo nome): `NAO_APLICAVEL`, `OPCIONAL`, `INDISPONIVEL`, `OBRIGATORIO`.

Executado (data 2027-03-15), atividade 09 (anexoSemFatorR V, anexoComFatorR III) e as demais: `anexos` ausente: `disponivel=true`, `anexosFaltantes=[]`, `OPCIONAL`; `anexos=III`: `disponivel=true`, `anexosFaltantes=["V"]`, `OBRIGATORIO`; `anexos=V`: `disponivel=true`, `anexosFaltantes=["III"]`, `INDISPONIVEL`; `anexos=III&anexos=V`: `[]`, `OPCIONAL`; `anexos=I,II`: 09 `disponivel=false`, `["III","V"]`, `INDISPONIVEL`; `anexos=` (vazio): todas as atividades com anexo ficam `disponivel=false` (`anexosFaltantes` com o(s) seu(s) anexo(s)) e a 90 permanece `disponivel=true`, `[]`, `NAO_APLICAVEL`; `anexos=I,,III`: vírgula dupla é tolerada (token vazio ignorado). Atividades sem anexo-com-fator-R (todas menos a 09) têm sempre `NAO_APLICAVEL`.

Lista real (data 2027-03-15, 15 atividades, ordem 01..14, 90; campos: `codigo`, `ordem`, `anexoSemFatorR`, `anexoComFatorR`, `sujeitaFatorR`, `rotuloAnexo`, `rotuloCurtoAnexo`, `tpDocsAdmissiveis`):
- 01: I, null, false, `I`, `I`, [55,65]; 02: I, null, false, `I, menos ICMS`, `I`, [55,65]; 03: II, null, false, `II`, `II`, [55,65]; 04: II, null, false, `II, menos ICMS`, `II`, [55,65];
- 05: III, null, false, `III, menos ISS, mais ICMS do I`, `III`, [57,63,67,93]; 06: III, null, false, igual à 05, `III`, [62];
- 07: III, null, false, `III`, `III`, [91]; 08: III, null, false, `III, menos o ISS`, `III`, [91]; 09: V, III, true, `III ou V`, `III ou V`, [91]; 10: III, null, false, `III`, `III`, [91]; 11: III, null, false, `III, menos o ISS`, `III`, [91]; 12: III, null, false, `III`, `III`, [91]; 13: IV, null, false, `IV`, `IV`, [91]; 14: IV, null, false, `IV`, `IV`, [91];
- 90: null, null, false, `Não tributável`, `Não tributável`, [55,57,62,63,65,67,91,93].
Os `tpDocsAdmissiveis` são strings no JSON (`["55","65"]`). Campos nulos (`anexoComFatorR`) são emitidos como `null` (ALWAYS). `data=2026-12-31` devolve `[]`; `data=2027-01-01` já devolve as 15.

Erros executados (400): ver 11.3.2. `GET /atividades/77?data=2027-03-15` é 404 de corpo vazio, sem `Content-Type` nem `X-CALC-*`. O parâmetro `anexos` NÃO é aceito em `GET /atividades/{codigo}` (o método do controller não o declara e o Spring o ignora); `buscarPorCodigo` usa sempre `anexos = null`, então `disponivel=true`, `anexosFaltantes=[]`, `OPCIONAL` para a 09 (conferido: `/atividades/09?anexos=III` devolve `OPCIONAL`).

### 12.2 `GET /calculadora/simples-nacional/atividades/{codigo}`

Mesmos parâmetros (`data` obrigatório; `anexos`, `tpDoc`, `cClassTrib` opcionais). `buscarPorCodigo` chama `listar(data, null, ...)` e filtra pelo código; inexistente: 404 SEM corpo; `data` ausente: 400.

### 12.3 `GET /versao`

`VersaoDomain` (NON_NULL), ordem: `versaoApp`, `versaoDb`, `descricaoVersaoDb`, `dataVersaoDb` (formato `yyyy-MM-dd`), `arquivoDb`, `ambiente`. `versaoApp` vem de `info.app.version` (1.0.2); `ambiente` de `versao.ambiente` (valor "testes" nos testes; [revisado] `"offline"` no serviço real); `arquivoDb` = `calculadora-pro.db`. Resposta real: `{"versaoApp":"1.0.2","versaoDb":"V0073","descricaoVersaoDb":"Nova tabela de Classificações Tributárias (IT 2025.002 v.1.71), publicada em 30/10/2026.","dataVersaoDb":"2026-11-09","arquivoDb":"calculadora-pro.db","ambiente":"offline"}`; cabeçalhos `X-CALC-APP-VERSION: 1.0.2`, `X-CALC-DB-VERSION: V0073`. `GET /api/versao/status` (perfil offline) responde 200 `{"aplicacaoAtualizada":false,"dbAtualizada":false,"dataDbAtualizada":false,"versaoAplicacaoLocal":"1.0.2","versaoDbLocal":"V0073","dataDbLocal":"2026-11-09"}` (fora do escopo; o campo `versaoDb` já traz o prefixo `V`). Dados da base: `VersaoBaseDadosService` via `findTopByOrderByIdDesc` em `VERSAO_BASE_DADO`; tabela vazia lança `IllegalStateException` e resulta em 500. Cabeçalhos `X-CALC-APP-VERSION` e `X-CALC-DB-VERSION` presentes na resposta.

---

## 13. Itens a confirmar e lacunas do material

1. `application.yml` base ausente: demais propriedades do perfil de nuvem desconhecidas. [revisado] O context-path `/api` e o perfil offline estão confirmados no serviço real (11.3, 1.1).
2. `calculadora-pro.db` ausente: valores de `TIPO_DFE_CALCULO_SIMPLES_NACIONAL` (casas, máximo de itens, IS, vocabulário), `ENQUADRAMENTO_REGIME_SIMPLES_NACIONAL`, `SITUACAO_ISS_PAR_ALIQUOTA_SIMPLES_NACIONAL`, `issNoSimples`, `admiteBeneficioMunicipal`, linhas NFS-e de `TIPO_RECEITA_BRUTA_SIMPLES_NACIONAL` e a lista de cClassTrib sem tratamento vêm dos testes, não do banco; o conteúdo final depende das migrações V0052 a V0073 (o código-fonte só tem até V0059). [revisado] Já se sabe que o `.db` final DIFERE da V0049 na atividade 09 (8.6).
3. [revisado, RESOLVIDO] Ordem dos campos do ProblemDetail, presença de `status`, `instance` e formato do `timestamp`: ver 11.3 e 1.2.
4. [revisado, RESOLVIDO] Corpos dos 400 de parâmetro obrigatório ausente (11.3.2). O corpo do 500 segue derivado do código (11.3.4). [revisado] Um 500 foi provocado e executado no clássico com um elemento `null` em `itens` (`"itens":[{...},null,...]`): `{"type":"http://rtc-simples/errors/erro-de-sistema-nao-previsto","title":"Erro de sistema não previsto","status":500,"detail":"Cannot invoke \"br.gov.serpro.rtc.api.simplesnacional.model.input.ItemSimplesInput.numero()\" because \"item\" is null","instance":"/api/calculadora/observabilidade/simples-nacional","timestamp":"..."}` (ordem `type,title,status,detail,instance,timestamp`; o `detail` é texto de NPE do Java, não reproduzível: no Rust basta um `detail` qualquer e o mesmo status/type/title).
5. [revisado, RESOLVIDO] Cabeçalhos `X-CALC-*`: presentes nos 200 dos POST e dos GET de atividades e versão; ausentes em GET erros, 4xx e 422 (1.3).
6. [revisado, RESOLVIDO] Textos de `MotivoNaoCalculoSimplesEnum` (5.3), avisos (5.2 item 10, 7.2) e catálogo `CodigoValidacaoSimples` (11.1) transcritos literalmente.
7. [revisado, RESOLVIDO] Atribuição dos argumentos de `memoriaCalculo` (6.3).
8. [revisado, RESOLVIDO] Pendente/suspenso NÃO entra em `totalTributos` (4.5).
9. [revisado, RESOLVIDO] Atividade 09: o `.db` final tem `anexoSemFatorR`=V e `anexoComFatorR`=III; a V0049 está desatualizada (8.6).
10. `descreverRegime` em NFSE com `regApIBSCBSSN` nulo: o Java imprime `"null"` via `String.format`, não lança exceção; reproduzir.
11. Normalização de `cAtivSN` difere entre os endpoints (clássico: `trim`; nao-assistido: `trim` e zero à esquerda). [revisado] Confirmado em execução no nao-assistido: `cAtivSN` `"9"` resolve como atividade `09` (`resolucaoAliquotas.itens[0].cAtivSN` = `"09"`).
12. Testes de integração e de unidade não lidos integralmente (`SimplesNacionalControllerTest` clássico, 983 linhas, só os trechos de erro e precisão; `MotivoEstadoSimplesControllerTest` não lido): conferir contra eles antes de homologar o porte.
13. [revisado] Corpo do 500 e `detail` das mensagens internas do Spring/Jackson em 400 (JSON malformado, corpo ausente) são texto de biblioteca: o porte deve garantir `type`, `title`, `status`, mas o `detail` literal não é reproduzível em Rust e não deve entrar em teste de paridade.

14. [PORTE RUST] Pendências marcadas `// A CONFIRMAR` no código (nenhuma afeta o corpus de 498 casos): (a) `Location` do 302 de `/api/` (usado `/api/swagger-ui/index.html`, não aparece no corpus); (b) `GET /api/versao/status` sem chamada de rede (campos remotos ausentes, indicadores falsos), como no corpus offline; (c) texto do erro de coerção de Boolean do Jackson; (d) sigla de DF-e desconhecida (`SiglasDFeEnum`); (e) ordem das mensagens de erro do Jackson com mais de um campo inválido; (f) dígitos Unicode em `Integer.valueOf`; (g) casos de firewall do Tomcat além de `..`, `.` e `%2F`.

## 14. Riscos para o porte

- Precisão: alíquotas de até 34 casas multiplicadas por base de 13 inteiros e 2 decimais, e por fator, produzem dezenas de casas; usar decimal exato (nunca `f64`) e arredondar APENAS onde o Java arredonda (2 casas por tributo; `vRBSNitem` e `vBC` arredondados antes de multiplicar a alíquota; alíquota de saída com 4 casas e `stripTrailingZeros`).
- `HALF_EVEN` em todos os pontos, inclusive no `DecimalFormat` da memória de cálculo (e não "round half up" do Rust por padrão).
- `stripTrailingZeros` e mínimo de 2 casas na alíquota exibida; `toPlainString` sem expoente.
- Ordem das validações e acúmulo de erros: o retorno antecipado ocorre só em VSN-016, VSN-017 e `NAO_IMPLEMENTADO`.
- Ordem dos campos JSON, `NON_NULL` versus `ALWAYS`; ordem de `objetos` (por `nObj`, estável, nulos primeiro) e de `resolucaoAliquotas.itens` (entrada).
- `DecimalFormat` pt-BR (milhar `.`, decimal `,`) na memória de cálculo.
- Datas por vigência (fato gerador), nunca a data atual.
