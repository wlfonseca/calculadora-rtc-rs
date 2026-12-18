# Regras do motor de cálculo do regime regular (Java v1.6.1)

Documento de especificação para o port em Rust. Fonte: `/private/tmp/claude-501/s/235483886153/scratchpad/rtc2/regular` (somente leitura).

## 0. Convenções deste documento

- Caminho abreviado `R/` = `src/main/java/br/gov/serpro/rtc/`. Toda citação é `arquivo:linha` relativa a `R/`.
- Os números de linha vieram da leitura do código; onde só aparece o arquivo, a regra vale para o arquivo inteiro (classes pequenas).
- "a confirmar" = não foi possível provar só pela leitura; diz-se o que falta.
- Nada foi compilado nem executado. O projeto Java nunca rodou nesta apuração. As tabelas do banco da seção 15 foram obtidas executando os scripts Flyway em um SQLite local (cópia em scratchpad).
- Não há código Rust aqui.

## 1. Visão geral e endpoints

Contexto: Spring Boot 3.5.16, Java 21, `server.servlet.context-path: /api` (`application-offline.yml`). Todas as rotas abaixo ficam sob `/api`.

| Método e rota | Controller | Observação |
|---|---|---|
| POST `/api/calculadora/regime-geral` | `api/controller/CalculadoraTributoController.java:40-59` | `@Valid OperacaoInput` |
| POST `/api/calculadora/observabilidade/regime-geral` | `api/controller/ObservabilidadeController.java:42-59` | SEM `@Valid`; valida à mão e acumula erros |
| GET `/api/calculadora/observabilidade/erros?codigo=` | `ObservabilidadeController.java` | devolve `{codigo, titulo, descricao}` ou 404 |
| POST `/api/calculadora/nfse/base-calculo` | `api/controller/NfseController.java:60-68` | SEM `@Valid` |

Cabeçalhos de resposta do cálculo (`CalculadoraTributoController`):
- `X-CALC-APP-VERSION` e `X-CALC-DB-VERSION` (`domain/service/VersaoAplicacaoService.java:24-28`). A versão do banco vem da tabela `VERSAO_BASE_DADO` (coluna `VRBD_VERSAO_BASE_DADO`; qual linha é lida: a confirmar em `VersaoBaseDados` repository).
- `x-warning-dados-simulados`, com o inteiro do enum `TipoWarningDadosSimulados`, só quando não nulo (seção 9).

Segurança: `config/security/WebSecurityConfig.java` libera tudo (`permitAll`), sem sessão, sem CSRF.

Jackson (`application-offline.yml`): `default-property-inclusion: NON_NULL`, `fail-on-unknown-properties: false` (campo desconhecido é ignorado), `property-naming-strategy: LOWER_CAMEL_CASE`, `write-dates-as-timestamps: false`. O `application.yml` base não está no repositório (a confirmar se acrescenta algo).

## 2. Convenções numéricas

Fonte única: `core/util/ArredondamentoUtils.java`.

- Precisão interna `8`, modo `HALF_EVEN` (`:41`, `:44`).
- `arredondarInterno(x)` = `x.setScale(8, HALF_EVEN)` (`:68`).
- `dividirPorCem(x)` = `x.divide(100, 8, HALF_EVEN)` (`:81`).
- `dividir(a,b)` (`:91`) com escala 8 HALF_EVEN.
- `multiplicar(a,b)` = `a.multiply(b)` e depois `setScale(8, HALF_EVEN)` (`:101`).
- `subtrair(a,b)` = `a.subtract(b)` e depois `setScale(8, HALF_EVEN)` (`:111`).
- `multiplicarPorCem(x)` = multiplica por 100 SEM reescalar (`:121`).
- `totalizar(lista)` = soma com `BigDecimal.add`, sem arredondar (`:132`).
- Os helpers "null-safe" devolvem `null` se qualquer operando for `null`.
- Formatadores de saída (usados nos serializers, seção 12):
  - `formatarMoeda`: `setScale(2, HALF_EVEN).toPlainString()` (`:154`).
  - `formatarAliquota`: `setScale(4, HALF_EVEN)`, `stripTrailingZeros`, escala mínima 2, `toPlainString` (`:175`). Ex.: 0.0500 vira "0.05"; 12.5 vira "12.50"; 8 vira "8.00".
  - `formatarQuantidade`: se `stripTrailingZeros().scale() <= 0` escreve `toBigInteger().toString()`; senão `setScale(4).toPlainString()` (`:192`). 1.00 vira "1"; 1.5 vira "1.5000".

Consequência (dupla rodada): valores intermediários ficam em escala 8; só na serialização são reduzidos a 2 casas (moeda) ou 4 (alíquota/quantidade). Os totais somam os valores de escala 8 SEM arredondar e só então formatam. O total pode diferir da soma dos itens já arredondados. O port tem de replicar isso, não "somar os campos já formatados".

Escala importa no TEXTO:
- `BigDecimal.movePointRight(2)` resulta em escala `max(escala-2, 0)`. Usado em `pIS`, `pAliq`, `pRedAliq` etc. Confirmado pelo golden "0.050000%" na memória de cálculo.
- A `memoriaCalculo` usa `BigDecimal.toString()` (não `toPlainString`): mostra "200.00000000" e pode sair em notação científica (ex.: `1E-8`) para valores minúsculos. O port precisa de um `toString` de BigDecimal compatível (escala e expoente).

## 3. Avaliador de expressões (JEXL)

Fonte: `domain/service/calculotributo/AvaliadorExpressaoAritmetica.java`.

- Engine JEXL 3.5.0, sandbox vazio, `strict(true)`, cache 512.
- Aritmética customizada `BigDecimalArithmetic`: divisão = `left.divide(right, MathContext.DECIMAL128)`; divisão por zero lança `ArithmeticException("Division by zero")`; `toBigDecimal`: `Number` via `new BigDecimal(n.toString())`, outro tipo lança exceção.
- `evaluate(expr, vars, escala)` (`:80`):
  1. `trim`. Se a expressão for exatamente o nome de uma variável, devolve o valor da variável COMO ESTÁ, sem reescalar (`:83-90`).
  2. Senão avalia com JEXL. Resultado `Number` vira BigDecimal e passa por `arredondarInterno` (escala 8). Resultado não numérico lança `NumberFormatException("Erro ao avaliar expressão: ...")` (`:106-113`).
- `entry(VariavelExpressao, v)` troca `null` por `ZERO`; então toda variável é não nula nas expressões.
- Variáveis (`VariavelExpressao.java`): baseCalculo, impostoSeletivoCalculado, baseCalculoInformada, impostoSeletivoInformado, aliquotaEfetiva, redutor, ajuste, aliquotaAdRem, aliquotaAdValorem, aliquotaReferencia, aliquotaPadraoOuReferencia, percentualReducao, pRedutorCompraGov, aliquota, quantidade, tributoCalculado, percentualDiferimento, aliquotaAdRemPrincipal, aliquotaAdRemSecundaria, variacaoPontoPercentual, pBio.

A confirmar (sem o jar do JEXL local): (a) o tipo dos literais ("1.00", "0.5", "100", "0"): em JEXL literal decimal sem sufixo costuma ser `Double`/`BigDecimal` conforme a flag da aritmética; (b) o `MathContext` do `multiply`/`add`/`subtract` do JEXL (provável exatos, sem arredondar, mas não provado); (c) a precedência e o tratamento de `(1-100/100)`. Recomendação: o port não deve implementar JEXL genérico. Basta o conjunto fechado de expressões da seção 15, mais a regra "resultado final em escala 8 HALF_EVEN" e a divisão DECIMAL128 (34 dígitos). Validar com os goldens da seção 17.

Detalhe de ordem: em `100/100` e `pRedutorCompraGov/100` a divisão ocorre com DECIMAL128 antes da multiplicação (precedência normal); só o resultado final é arredondado a 8.

## 4. Fluxo geral do POST regime-geral

`domain/service/CalculadoraService.java:37-56` (`calcularTributos`), nesta ordem:

1. Se `uf == null`, `uf` = UF do município (`municipioService.buscarUfPorMunicipio`, `findById`).
2. `ufService.validarUf` (REG-020 se não existe; busca `UPPER(:sigla)`).
3. `municipioService.validarMunicipio` (consulta agregada: COUNT=0 resulta REG-019; município de outra UF resulta REG-018).
4. `tipoDfeService.buscarPorTipo(tpDoc, dataFatoGerador)`: `tpDoc` nulo resulta `null`; inexistente ou fora de vigência resulta REG-028; NFEABI e DERE lançam `ErroFaltaImplementacao` (CAL-007) com a mensagem `Tipo de documento fiscal (tpDoc) de código %d (%s) não possui tratamento implementado na Calculadora`.
5. Itens processados com `parallelStream().map(...).sorted().toList()`. Com vários itens inválidos, QUAL exceção sobe é não determinística (a confirmar a ordem observada nos testes). O port deve escolher uma regra determinística: o item de menor `numero`/índice é o candidato mais seguro.
6. `oper` (gCompraGov): copiado via ModelMapper; `pRedutor` vem de `redutorCompraGovService.buscarValorRedutor(tpEnteGov, data)` (seção 8).
7. `total` = `ValoresTotaisDomain.create(detalhes)` (seção 11).

Cada objeto de saída tem `calculoSimulado = item.aliquotasNominais != null` (`CalculadoraService.java:80`).

Data do fato gerador (`api/model/input/OperacaoInput.java:80-90`, `getFatoGeradorAplicavel`): data de `dhFatoGerador`; senão de `dataHoraEmissao` (deprecado); senão `DataFatoGeradorNaoInformadaException` (REG-021, HTTP 400, por ser `CampoInvalidoException`). Só a PARTE DE DATA é usada: `OffsetDateTime.toLocalDate()` (`OperacaoInput.java:82,84`) mantém a data como escrita no texto, sem converter fuso (`2027-01-01T00:00:00-03:00` dá 2027-01-01).

## 5. Processamento de cada item

Fonte: `domain/service/ProcessamentoItemService.java` (622 linhas). Ordem exata:

1. Defaults que MUTAM o item: `quantidade` nula vira 1; `unidade` nula vira "UN" (`:98-99`).
2. Base de cálculo:
   - Se `gComponentesBC` informado: `validarBaseCalculoComComponentes` (`:109-117`, `:338-377`).
   - Senão: `validarBaseCalculoLegado` (`:394-425`).
3. `validarNcmNbs` (`:606-620`): NCM e NBS juntos = REG-001; NCM inexistente = REG-002; NBS inexistente = REG-003.
4. `situacaoTributariaService.validarCst(cst, tributo 2, data)` (`:122`): REG-004 se não existir.
5. `validarAliquotasNominais` (`:455-475`), `ANO_LIMITE = 2027`:
   - Ano < 2027 e qualquer alíquota nominal informada: REG-036.
   - Ano >= 2027, CST com `inGrupoIbsCbs` e faltando `cbs`, `ibsEstadual` ou `ibsMunicipal`: REG-037.
6. `obterTratamentoClassificacao` (`:145-285`):
   - Busca a classificação CBS/IBS (tributo 2) vigente na data (REG-005 se faltar).
   - `validarClassificacaoTributariaCbsIbs`: o vínculo CST x cClassTrib (REG-006) só é verificado quando `ncm` ou `nbs` vem informado (`:583-598`). Quirk a replicar.
   - `validarVinculoTipoDfe` (REG-029) quando há `tipoDfe`.
   - Busca o tratamento (REG-008 se não achar).
   - Se o tratamento tem `inExigeGrupoDesoneracao`: exige `tributacaoRegular` (REG-009); troca cst e cClassTrib pelos da `tributacaoRegular`, revalida; se o tratamento original `inIncompativelComSuspensao`, REG-010; marca `temDesoneracao=true`.
   - Senão, se `tributacaoRegular` veio informada junto com `tipoDfe != null`: só valida o vínculo com o tipoDfe. Nenhum ponto do código lança `TributacaoRegularInformadaIndevidamenteException` (grep em `R/`: só a declaração e o `ProblemType`), então REG-022 é código morto: `tributacaoRegular` informada sem o tratamento exigi-la é simplesmente ignorada.
   - Nomenclatura:
     - Com `tipoDfe`: `validacaoNomenclaturaService.validar(..., PERMISSIVO)` (REG-030, REG-031, REG-033).
     - Sem `tipoDfe`: se `ncm` e `nbs` ambos vazios, `validarNcmAplicavel(ncm)` e `validarNbsAplicavel(nbs)`; só ncm, `validarNcmAplicavel`; só nbs, `validarNbsAplicavel`.
   - Imposto Seletivo: `analisarAliquotaImpostoSeletivo` (`:503-565`), ver abaixo.
   - IS fora do tipoDfe admitido (só NFE e NFCE): REG-032 quando há alíquota encontrada.
   - Desde 2027, sem alíquota mas com registro de incidência (`existeIncidenciaImpostoSeletivo`, `:492-501`): sem grupo `impostoSeletivo` REG-013; com grupo REG-035.
   - Alíquota encontrada sem grupo `impostoSeletivo`: REG-013.
   - `validarQuantidadeEUnidade` (`:427-447`): mensagens de `ErroGenerico` (REG-023).
   - `validarCst(IS, tributo 1)`, classificação IS (tributo 1), vínculo CST, tratamento IS.
   - Grupo `impostoSeletivo` informado sem incidência é ignorado: a exceção está comentada (`:269-271`). A validação NCM/NBS contra o anexo do IS está desabilitada (`:306-327`).
7. Monta `OperacaoModel` com `pRedutor` e `codigoUf` (`ufService.buscar`).

### 5.1 Base de cálculo legada (`validarBaseCalculoLegado`, `:394-425`)

Entradas: `item.baseCalculo` (BC), `impostoSeletivo.baseCalculo` (BCIS), `impostoSeletivo.impostoInformado` (II).
- Sem IS e sem BC: REG-025.
- IS presente sem `impostoSeletivo.baseCalculo`: REG-023.
- IS presente e BC ausente: `BC = arredondarInterno(BCIS + (II ?? 0))`.
- II informado e `BC.compareTo(BCIS + II) != 0`: REG-026.
- II ausente e `BC < BCIS`: REG-027.
Comparações por `compareTo` (escala não conta).

### 5.2 Base de cálculo com componentes (`validarBaseCalculoComComponentes`, `:338-377`)

- `tpDoc` deve ser 55 ou 65: `BaseCalculoUnificadaService.java:44-46` lança `CampoInvalidoException` (REG-024, HTTP 400) com a mensagem `Tipo de documento deve ser 55 (NF-e) ou 65 (NFC-e)`. Isso ocorre também com `tpDoc` nulo.
- O ano vem de `getFatoGeradorAplicavel().getYear()` (`ProcessamentoItemService.java:343`).
- Natureza inferida: `ncm` informado = BEM; `nbs` = SERVICO; ambos ou nenhum = nula.
- Com grupo IS: usa `baseIS` calculada pelo `BaseCalculoUnificadaService`; negativa gera REG-023 com `A base de cálculo do Imposto Seletivo calculada a partir dos componentes é negativa`. A BC do IS declarada é comparada com `compareTo(arredondarInterno(calculada))`: diferente gera REG-034; se a declarada for nula, é preenchida com a calculada.
- Sem grupo IS: usa `baseRG` com a mesma lógica sobre `item.baseCalculo`.

Base unificada (`domain/service/basecalculo/BaseCalculoUnificadaService.java`; `ElementoBaseCalculo`):

(`api/model/input/basecalculo/enumeration/ElementoBaseCalculo.java`, enum linhas iniciais; regra `campoCompoeBase`)

| Componente | Operação | Bases | Natureza | Anos | tpDoc |
|---|---|---|---|---|---|
| vProd, vFrete, vSeg, vOutro | SOMA | RG, IS, SN | qualquer | 2026-2033 | 55, 65 |
| vII | SOMA | RG, IS | BEM | 2026-2033 | 55 |
| vIS | SOMA | RG, SN | qualquer | 2027-2033 | 55, 65 |
| vDesc | SUBTRAI | RG, IS, SN | qualquer | 2026-2033 | 55, 65 |
| vPIS, vCOFINS | SUBTRAI | RG, IS | qualquer | 2026-2026 | 55, 65 |
| vICMS | SUBTRAI | RG, IS | BEM | 2026-2032 | 55, 65 |
| vICMSUFDest | SUBTRAI | RG, IS | BEM | 2026-2032 | 55 |
| vFCP | SUBTRAI | RG, IS | BEM | 2026-2032 | 55, 65 |
| vFCPUFDest | SUBTRAI | RG, IS | BEM | 2026-2032 | 55 |
| vICMSMono | SUBTRAI | RG, IS | BEM | 2026-2032 | 55, 65 |
| vISSQN | SUBTRAI | RG, IS | SERVICO | 2026-2032 | 55, 65 |

`campoCompoeBase` = ano dentro da vigência E (natureza do elemento nula OU natureza do item igual) E tpDoc válido. Natureza do item nula não compõe elementos com natureza definida. Os avisos de não composição têm texto fixo (`motivoNaoComposicao`), irrelevante no regime-geral.

Resultado: `baseX = subtrair(soma, subtrai)` (escala 8 HALF_EVEN). Valor nulo ou zero é ignorado; componente que não compõe a base gera "aviso" (não usado no regime-geral). A ordem dos avisos é não determinística (`Set.of`), irrelevante aqui. 
### 5.3 Alíquotas de Imposto Seletivo (`analisarAliquotaImpostoSeletivo`, `:503-565`)

- Alíquotas nominais só valem se existir o grupo `impostoSeletivo`.
- `adRem` informado sem unidade: REG-023.
- NCM com 8 dígitos: adValorem do banco (tributo 1) e adRem do banco (com a unidade do banco).
- NBS com 9 dígitos: só adValorem, por `AliquotaAdValoremServicoService.buscarAliquotaAdValorem(nbs, 1, null, data)`.
- Se adValorem ou adRem não nulo, devolve `AliquotaImpostoSeletivoModel`; senão `null`.
- Consulta de serviço com múltiplas linhas: `ErroGenerico` "Consulta retornou múltiplos valores quando apenas um era esperado." (REG-023). As consultas de produto usam `ORDER BY LENGTH DESC LIMIT 1` (prefixo mais longo do NCM/NBS, descontando exceções).

## 6. Orquestração do cálculo por item

`domain/service/calculotributo/CalculoTributoService.java` (586 linhas):

1. Imposto Seletivo primeiro: `calcularImpostoSeletivo(1, ...)` e depois a memória.
2. CBS, IBS Estadual e IBS Municipal em paralelo (`CompletableFuture`). Falhas são desembrulhadas em `:132-151`. Se mais de um falhar, qual vale é não determinístico; o port deve fixar ordem (sugestão: CBS, depois IBSUF, depois IBSMun).
3. Flags (`:116-119`): `calcularIBSEstadual = calculoIbsHabilitado || nbs não em branco || possuiAliquotaIbsInformada(item, IBS_ESTADUAL)`; idem municipal. `application.ibs.enabled` = true no perfil offline. Um tributo com `calcularTributo=false` devolve `null`.
4. `getIBSCBS` (`:215-228`): se há `gIBSCBSMono`, `gIBSCBS` é `null` (`:221`). `gTransfCred`, `gAjusteCompet`, `gEstornoCred`, `gCredPresOper`, `gCredPresIBSZFM` são sempre `null` (`:520-547`). `gDevTrib` nunca é populado.
5. `getGIBSCBS` (`:231-281`):
   - `pTransferenciaCBS` via `transferenciaService.getPercentualTransferencia(data)`; ausência lança `RuntimeException` (HTTP 500).
   - Consolida a compra governamental BRUTA e calcula a EFETIVA (seção 8).
   - `trataImpactoCompraGov` para CBS, IBSUF e IBSMun (`:284-352`): `gRed` é criado com `pRedAliq=0` se nulo. Com `tributacaoRegular`: `pRedAliq=0`, `pAliqEfet=0`, `tributoDevido=0`; o grupo regular recebe `aliquotaEfetiva` e `tributoDevido` da efetiva. Sem `tributacaoRegular`: `pAliqEfet` e `tributoDevido` vêm da efetiva.
   - `vBC = getVBC(ibsMun, getVBC(ibsEst, getVBC(cbs, null)))`: vale a primeira BC não nula, na prioridade CBS, IBSUF, IBSMun.
   - `vIBS = vIBSUF + vIBSMun` (`:354-358`).
   - `gTribCompraGov` usa a compra governamental BRUTA; se `tributacaoRegular != null` e compraGov não nula, `zerarValores()` (`:268-271`).
   - Se só alguns tributos têm compraGov: `RuntimeException` (`:496-499`).
6. `getTributacaoRegular` (`:417-471`): o primeiro grupo não nulo entre CBS, IBSUF e IBSMun define `CSTReg` e `cClassTribReg`. QUIRK: `getTributacaoRegularIBSUF` devolve `null` quando o IBSUF não tem `tributacaoRegular`, descartando o builder já criado a partir do CBS (`:428-441`). A confirmar com goldens se o resultado final perde o grupo; replicar o comportamento observado, não a intenção.
7. `getMonofasia` (`:549-584`): `vTotIBSMonoItem = vIBSMono + vIBSMonoReten - vIBSMonoDif`; idem CBS. O IBS monofásico considera só o IBS Estadual.

## 7. Cálculo de CBS e IBS (`CalculoCbsIbsService.calcularCbsIbs`, `:97-496`)

Constantes: `PBIO=30`, `PDIF=100`, `VARIACAO_EAC=5`, `ALIQUOTA_EAC=0.1922`, `ALIQUOTA_GASOLINA_TIPO_A=0.7925`.

Sequência:
1. Busca tratamento, classificação (vigente na data) e `situacaoTributaria` (item cst, tributo, data). Com `temTributacaoRegular`, cst e cClassTrib vêm da `tributacaoRegular`. Falta: CAL-009 (tratamento), CAL-012 (tributo x situação), CAL-011 (fundamentação), CAL-001 (alíquota).
2. `if (tratamento.isInPossuiAjuste()) throw new ErroFaltaImplementacaoException(classificacao.codigo())` (`CalculoCbsIbsService.java:135-139`), INCONDICIONAL. O bloco comentado que vem depois (`:141` em diante) é a checagem de `incompativelComSuspensao`, não de monofasia. O tratamento avaliado é o `tratamentoClassificacaoCbsIbs` (`CalculoTributoService.java:113,123,128,204`; busca em `CalculoCbsIbsService.java:111-112`). Em itens com desoneração esse já é o tratamento da classificação da `tributacaoRegular`: o item troca cst e cClassTrib e sobrescreve `tratamentoClassificacaoCbsIbs` (`ProcessamentoItemService.java:166-181`); o tratamento original da classificação que exige desoneração fica em `tratamentoClassificacaoCbsIbsDesoneracao` e só alimenta a memória de cálculo (`CalculoTributoService.java:82-90,203`). Efeito: cClassTrib que não exige desoneração responde CAL-007 / NAO_IMPLEMENTADO quando o seu tratamento vigente tem `TRTR_IN_POSSUI_AJUSTE=1`; cClassTrib que exige desoneração (tratamentos 22, 38, 39, 41; ex.: 550001, 550023) responde CAL-007 só se o tratamento da classificação informada em `tributacaoRegular` tem ajuste=1. No banco gerado pelas migrações V0002-V0059, juntando `TRATAMENTO_CLASSIFICACAO`, `CLASSIFICACAO_TRIBUTARIA` e `TRATAMENTO_TRIBUTARIO` pelas vigências, em 2026-06-01 e em 2027-01-01 os cClassTrib sem desoneração e com ajuste são 620001-620007, 800001, 800002, 810001, 811001-811003, 830001, 221002, 221003 e 221004. 550023 usa o tratamento 41 (ajuste=1) mas exige desoneração, então não entra nessa lista. 220001-220003 e 221001 não entram (221001 usa o tratamento 43, sem ajuste). Confirmado por `ObservabilidadeControllerTest.java:46`: o item 2 de `entrada.json` (cst 620, cClassTrib 620001) dá `NAO_IMPLEMENTADO`. Recalcular a lista no banco real, não neste inventário. Como todo tratamento de monofasia (23-28, 41) também tem ajuste=1, o `grupoMonofasia` (seção 7.2) é inalcançável, exceto no tratamento 41 quando usado como tratamento original de desoneração (caso em que não é avaliado no cálculo). O ramo "Uniforme setorial com `inPossuiMonofasia`" (`:208-280`) existe no código.
3. `percentualReducao`: se `inPossuiPercentualReducao`, `dividirPorCem(percentualReducaoService.buscar(cClassTrib, tributo, data))`; ausência = CAL-010. No banco todos os 43 tratamentos têm esse flag = 1.
4. `tipoAliquota` vem da classificação; para cClassTrib "510001" é forçado a "Padrão" (`:198`).
5. Escolha da alíquota (`:208-280`):
   - "Padrão": alíquota nominal informada vira `nominal/100` com `aliquotaInformadaAplicada=true`; senão `aliquotaPadrao` (seção 7.1).
   - "Uniforme nacional (referência)": mesmo padrão, com `aliquotaReferencia`.
   - "Uniforme setorial": com `inPossuiMonofasia` fixa as constantes (adRemPrincipal=0.7925, adRemSecundaria=0.1922, pBio=0.30, pDif=1, variação=5) e mantém `aliquotaDivididaPorCem=false`; senão nominal, ou `buscarAliquotaUniformeSetorial`; ausência: `ErroGenerico` "Alíquota uniforme setorial não encontrada em {data}".
   - "Fixa": nominal ou `buscarAliquotaFixa`; ausência: "Alíquota fixa não encontrada em {data}".
   - "Sem alíquota": nominal (com divisão por 100) ou ZERO.
   - "Alíquotas Combinadas (Ad Valorem e Ad Rem)": nada.
   - Qualquer outro: `TipoAliquotaDesconhecidoException` (CAL-006).
6. `resultadoAliquota`: se `aliquotaInformadaAplicada` e a expressão de alíquota NÃO casa `.*\baliquota\b.*`, `resultadoAliquota = valorAliquota`; senão, se a expressão não está em branco, avalia (variáveis: aliquota, quantidade, percentualReducao, e as de monofasia).
7. Avaliações em ordem:
   a. `expressaoAliquotaEfetiva` (inclui `pRedutorCompraGov`).
   b. `expressaoBaseCalculo`; resultado negativo vira 0 (`:350-354`).
   c. `expressaoTributoCalculado`.
   d. `expressaoTributoDevido`, se não em branco.
   e. Diferimento SÓ se `expressaoPercentualDiferimento` E `expressaoValorDiferimento` não estão em branco (`isNoneBlank`, `:405-456`). Calcula `vDif`; depois `tributoCalculado = arredondar(tributoCalculado - vDif)` e `tributoDevido = arredondar(tributoCalculado[já subtraído] - vDif)`, ou seja, subtrai `vDif` duas vezes (`:445-446`). Ambos com piso 0. Replicar literalmente. Hoje, no banco, a expressão de diferimento usa `tributoCalculado*1.00` (tratamentos 20 e 21), então `vDif = tributoCalculado` e o resultado final é 0 (piso).
8. Se `!situacaoTributaria.inGrupoIbsCbs` o resultado é `null` (`:458`).
9. Montagem do retorno (`:474-495`):
   - `grupoReducao` é `null` se `!inGrupoReducao` ou (`temTributacaoRegular && tpEnteGov == null`); senão `obterGrupoReducao` (null se `percentualReducao` ou `aliquotaEfetiva` nulos; `pRedAliq = pRed.movePointRight(2)`; `pAliqEfet = aliquotaDividida ? efetiva.movePointRight(2) : efetiva`).
   - `compraGovernamental` só quando `tpEnteGov != null` (`pAliq = efetiva.movePointRight(2)`, `vTrib = tributoDevido`).
   - `tributacaoRegular` via `obterGrupoDesoneracao`: `aliquotaEfetiva = aliquota * (1 - pRed)` quando `possuiPercentualReducao`; `tributoDevido = multiplicar(base, efetiva)`; `aliquotaEfetiva` em `movePointRight(2)` se dividida por 100.
   - `grupoDiferimento`: `vDif` e `pDif * 100`.
   - `grupoMonofasia`.
   - `tributoCalculado` e `tributoDevido` ficam ZERO se `temTributacaoRegular`.
   - `aliquota = movePointRight(2)` quando dividida por 100.
   - `baseCalculo`, `quantidade`.

### 7.1 Alíquota padrão (`AliquotaPadraoService`, `AliquotaResultadoDTO`)

- `AliquotaPadraoRepository`: JPQL com `AliquotaReferencia` e left join em `AliquotaPadrao`, por UF ou município.
- `valorReferencia` obrigatório: ausência = CAL-003. `valorPadrao` negativo = CAL-005. Inconsistências: CAL-002, "FormaAplicacaoNaoDefinida", "FormaAplicacaoNaoTratada".
- `formaAplicacao` (`domain/model/dto/AliquotaResultadoDTO.java:44-48`; também `domain/model/entity/AliquotaPadrao.java:72-76`): ACRESCIMO = ref + padrão; DECRESCIMO = ref - padrão; SUBSTITUICAO = padrão. `valorAplicavel` = padrão ou referência.
- Banco atual (gerado das migrações): `ALIQUOTA_PADRAO` fica com 0 linhas (V0015 removeu as fictícias); `ALIQUOTA_REFERENCIA` tem 3 linhas em 2026 (CBS 0.9, IBSUF 0.1, IBSMun 0.0). Fora de 2026, só alíquota nominal informada permite calcular, caso contrário CAL-001/CAL-002/CAL-003.

### 7.2 Monofasia (`obterGrupoMonofasia`, `:620-665`)

Quatro etapas (padrão, retenção, retido anteriormente, diferimento), conforme os flags `CLTR_IND_GMONO*` da classificação. Fórmulas das expressões na seção 15. `obterFatorBioCombustivel = dividir(30, 100 - 30)`. Inalcançável hoje (ver passo 2 da seção 7): todo tratamento de monofasia tem ajuste=1 e para em CAL-007 antes. Não implementar no port da primeira versão; só reservar o contrato JSON.

## 8. Compra governamental

- Entrada: `gCompraGov {tpEnteGov, tpOperGov}`; saída `oper.gCompraGov {tpEnteGov, pRedutor, tpOperGov}` (ordem de `CompraGovernamentalDomain`).
- `tpEnteGov`: 1 União; 2 Estado; 3 Distrito Federal (equivale a Estado); 4 Município; 5 Consórcio (equivale a Município); 6 Comitê Gestor (equivale a Município). `@JsonValue` = inteiro. Valor inválido: exceção (golden `cenario_00_tipo_ente_invalido_input.json`, `tpEnteGov: 7`). `tpOperGov`: 1 a 5.
- `pRedutor` (`RedutorCompraGovernamentalService`): `tpEnteGov` nulo = ZERO; senão o valor do banco vigente na data; ausência: `RuntimeException("Redutor de compra governamental não encontrada.")` (HTTP 500). Banco atual: 1 linha, `0.0`, vigência 2026-01-01 sem fim.
- A expressão de alíquota efetiva usa `(1 - pRedutorCompraGov/100)`.
- `TributacaoCompraGovernamentalDomain.getValoresEfetivos` (`api/model/roc/TributacaoCompraGovernamentalDomain.java:83-154`):
  - Antes de 2027-01-01: devolve ele mesmo.
  - União: `pAliqCBS = CBS + IBSUF + IBSMun`; `vTribCBS` idem; IBS = 0.
  - Estado e DF: `t = pTransferenciaCBS/100`; CBS final = `CBS - CBS*t`; IBSUF = (parte transferida) + UF + Mun; IBSMun = 0.
  - Município, Consórcio, Comitê: igual, com o resultado em IBSMun e UF = 0.
  - Aritmética `add/multiply/subtract` simples, SEM reescalar.
- `pTransferenciaCBS` (`TRANSFERENCIA_CBS_ENTE_GOV`): 2026-2028 = 0; 2029 = 10; 2030 = 20; 2031 = 30; 2032 = 40; 2033 em diante = 100. Lido por data.
- No JSON de saída, `gTribCompraGov` usa os valores BRUTOS; `gRed.pAliqEfet` e `vIBSUF` usam os EFETIVOS (confirmado em `cenario_02_estado_output_regime_geral.json`).
- Goldens: `src/test/resources/entradas/calculoscorretos/compras-governamentais/testes/cenario_0X_*_{input,output_regime_geral}.json` (6 cenários).

## 9. Imposto Seletivo e aviso de dados simulados

### 9.1 Imposto Seletivo (`CalculoImpostoSeletivoService.java`, 218 linhas)

- Só as expressões de base de cálculo, tributo calculado e tributo devido são avaliadas. Os blocos de alíquota e alíquota efetiva estão comentados, então `aliquota` e `aliquotaEfetiva` valem 0 no contexto. `impostoSeletivoCalculado` = ZERO.
- `aliquotaAdValorem` entra dividida por 100; `aliquotaAdRem` entra como veio.
- Expressões no banco (tratamento 1, "com cálculo"): base `baseCalculoInformada`; tributo calculado `baseCalculo*aliquotaAdValorem+quantidade*aliquotaAdRem`; devido `tributoCalculado`. Tratamento 2, "sem cálculo": base `baseCalculoInformada`; calculado `0`; devido `tributoCalculado`.
- Saída (`ImpostoSeletivoDomain`): `CSTIS`, `cClassTribIS`, `vBCIS`, `pIS` (= adValorem com `movePointRight(2)`), `pISEspec` e `adRemIS` (ambos = adRem), `uTrib`, `qTrib`, `vIS` (= tributo devido; `null` se a expressão é vazia), `memoriaCalculo`.

### 9.2 Cabeçalho x-warning-dados-simulados (`domain/service/AvisoDadosSimuladosService.java`, método `getWarningDadosSimulados`)

Valores (`domain/model/enumeration/TipoWarningDadosSimulados.java`): CASO_GERAL=1; CASO_COMPRAS_GOVERNAMENTAIS=2; CASO_IMPOSTO_SELETIVO=3; CASO_COMPRAS_GOVERNAMENTAIS_IS=4; CASO_ALIQUOTAS_FICTICIAS=5; CASO_CALCULOS_SIMULADOS=6.
Ordem exata das decisões, sobre a data do fato gerador `d`:
1. `d > 2026-12-31`: 6 (retorna já).
2. Varre os itens: `temAliquotasFicticias` se algum `cst` é "010", "220" ou "221"; `temImpostoSeletivo` se algum item tem o grupo `impostoSeletivo`. `temComprasGovernamentais` NUNCA é setado (há um `TODO`), então os valores 2 e 4 não são emitidos hoje.
3. `temAliquotasFicticias` e `d > 2025-12-31`: 5.
4. `d < 2027-01-01`: sem cabeçalho.
5. IS e compra governamental: 4 (inalcançável). IS: 3. Compra governamental: 2 (inalcançável). Senão: 1.
Linhas em `AvisoDadosSimuladosService.java`: passo 1 `:27-29`; passo 3 `:49-50`; passo 4 `:53-54`; passo 5 `:57-69`. Na prática: data em 2027 ou depois dá sempre 6 (passo 1); data até 2026 dá 5 (CST 010/220/221 e data depois de 2025-12-31) ou ausência de cabeçalho (passo 4, caso comum). Só o passo 5 (retornos 1, 2, 3 e 4) é código morto, pois exige data de 2027 ou depois e o passo 1 já retornou.

## 10. Memória de cálculo

`domain/service/MemoriaCalculoService.java` (133 linhas) e `token/*`. Só é gerada se `application.memoriacalculo.enabled` (true no perfil offline).
- Modelo: texto da `CLTR_MEMORIA_CALCULO` da classificação, com placeholders `[chave]`; chave desconhecida vira vazio; colchete sem fechamento deixa o texto como está; texto vazio vira `Texto de memória de cálculo não encontrado`.
- Chaves CBS/IBS (`MemoriaCalculoService.java:86-99`; `quantidade` = `toString()` ou "0" se nula, `:92`): norma (`FDLG_TEXTO_CURTO`), tratamento (descrição), base_calculo, aliquota_ad_valorem, aliquota_ad_rem, quantidade, unidade, percentual_reducao, percentual_diferimento, valor_diferimento, aliquota_desoneracao ("0"), montante_desoneracao ("0").
- Chaves IS (`MemoriaCalculoService.java:120-127`; `quantidade` = `Objects.toString(quantidade, "")`, `:126`, vazio se nula): norma, tratamento, base_calculo, aliquota_ad_valorem, aliquota_ad_rem, quantidade, unidade.
- Todos os números com `BigDecimal.toString()` (ver seção 2).

## 11. Totais (`ValoresTotaisDomain.create`, `api/model/roc/ValoresTotaisDomain.java:26`, `api/model/roc/*` e `roc/reduce`)

- Somente itens calculados entram. Lista de itens vazia gera `IBSCBSTot = null`.
- Somas sem arredondar (escala 8), formatadas só na serialização.
- `gIBSUF`, `gIBSMun`, `gCBS` e `gMono` sempre existem nos totais, zerados quando não há dado.
- Estrutura na seção 12.

## 12. Formatos JSON

### 12.1 Entrada (campos em ordem de declaração; só campos, sem getters: `@JsonAutoDetect(fieldVisibility=ANY)`)

`OperacaoInput` (`api/model/input/OperacaoInput.java:34-74`): `id` (obrigatório), `versao` (obrigatório), `dhFatoGerador`, `dataHoraEmissao` (deprecado), `municipio` (obrigatório, Long, 0..9999999), `uf` (tamanho exato 2), `tpDoc` (Integer, 1..999), `gCompraGov`, `itens` (obrigatório, não vazio).

`ItemOperacaoInput`: `numero` (obrigatório, 1..9999999), `ncm`, `nbs`, `cst` (obrigatório, `\d+`, tamanho 3), `cClassTrib` (obrigatório, `\d+`, tamanho 6), `baseCalculo` (>= 0, até 13 inteiros e 2 decimais), `quantidade` (até 11 inteiros e 4 decimais), `unidade`, `impostoSeletivo`, `tributacaoRegular`, `gComponentesBC`, `aliquotasNominais`.

`ImpostoSeletivoInput`: `cst`(3), `cClassTrib`(6), `baseCalculo` (obrigatório, >= 0, 13,2), `quantidade` (11,4), `unidade`, `impostoInformado` (13,2).

`TributacaoRegularInput`: `cst`(3), `cClassTrib`(6).

`AliquotasNominaisInput`: `cbs`, `ibsEstadual`, `ibsMunicipal` (>= 0, 3 inteiros e 4 decimais, máx 100); `impostoSeletivo {adValorem (3,4, máx 100), adRem (>= 0)}`.

`ComponentesBaseCalculoInput` (todos >= 0, sem limite de dígitos): vProd, vFrete, vSeg, vOutro, vII, vIS, vDesc, vPIS, vCOFINS, vICMS, vICMSUFDest, vFCP, vFCPUFDest, vICMSMono, vISSQN.

Datas: `LocalDate` por regex `\d{4}-\d{2}-\d{2}`; `OffsetDateTime` por regex `\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}([+-]\d{2}:\d{2}|Z)`. Erro de formato: `Campo '%s' [%s] inválido. Formato esperado: '%s'. Exemplo de valor: '%s'`.

Mensagens do Bean Validation dependem de locale (a confirmar o locale padrão do servidor) e de `ValidationMessages`; o handler monta `Um ou mais campos são inválidos - [campo: mensagem] ...` (`api/exceptionhandler/ApiExceptionHandler.java:82-98`).

### 12.2 Saída (`@JsonInclude(NON_NULL)`, ordem por `@JsonPropertyOrder`)

Todos os números saem como STRING, formatados pelos serializers de `config/serializer`: `TDec1302` (moeda, escala 2), `TDec0302_04` (alíquota, seção 2), `TDec1104OpRTC` (quantidade), `StringTCST` (`\d{3}`), `StringTcClassTrib` (`\d{6}`), `StringUTrib` (1 a 6 caracteres). Valor negativo lança `IllegalArgumentException` (HTTP 500). Pretty-print com " : " nos goldens.

- `ROCDomain`: `oper`, `objetos`, `total`.
- `OperacaoConsumoDomain`: `gCompraGov`.
- `ObjetoDomain`: `nObj`, `tribCalc`, `calculoSimulado` (boolean primitivo, SEMPRE emitido).
- `TributosDomain`: `IS`, `IBSCBS`.
- `IBSCBSDomain`: `CST`, `cClassTrib`, `indDoacao`, `gIBSCBS`, `gIBSCBSMono`, `gTransfCred`, `gAjusteCompet`, `gEstornoCred`, `gCredPresOper`, `gCredPresIBSZFM`.
- `GrupoIBSCBSDomain`: `vBC`, `gIBSUF`, `gIBSMun`, `vIBS`, `gCBS`, `gTribRegular`, `gTribCompraGov`.
- `IBSUFDomain`: `pIBSUF`, `gDif`, `gDevTrib`, `gRed`, `vIBSUF`, `memoriaCalculo`. `IBSMunDomain` (`api/model/roc/IBSMunDomain.java:27`): `pIBSMun`, `gDif`, `gDevTrib`, `gRed`, `vIBSMun`, `memoriaCalculo`. `CBSDomain` (`api/model/roc/CBSDomain.java:28`): `pCBS`, `gDif`, `gDevTrib`, `gRed`, `vCBS`, `memoriaCalculo`. Defaults ZERO em `pX` e `vX` (campos inicializados com `ZERO`).
- `ReducaoAliquotaDomain`: `pRedAliq`, `pAliqEfet`. `DiferimentoDomain`: `pDif`, `vDif`.
- `TributacaoRegularDomain`: `CSTReg`, `cClassTribReg`, `pAliqEfetRegIBSUF`, `vTribRegIBSUF`, `pAliqEfetRegIBSMun`, `vTribRegIBSMun`, `pAliqEfetRegCBS`, `vTribRegCBS` (padrão ZERO).
- `TributacaoCompraGovernamentalDomain`: `pAliqIBSUF`, `vTribIBSUF`, `pAliqIBSMun`, `vTribIBSMun`, `pAliqCBS`, `vTribCBS`.
- `ImpostoSeletivoDomain`: `CSTIS`, `cClassTribIS`, `vBCIS`, `pIS`, `pISEspec`, `adRemIS`, `uTrib`, `qTrib`, `vIS`, `memoriaCalculo`.
- `MonofasiaDomain`: `gMonoPadrao`, `gMonoReten`, `gMonoRet`, `gMonoDif`, `vTotIBSMonoItem`, `vTotCBSMonoItem`.
  - `MonofasiaPadraoDomain`: `qBCMono`, `adRemIBS`, `adRemCBS`, `vIBSMono`, `vCBSMono`.
  - `MonofasiaRetencaoDomain`: `qBCMonoReten`, `adRemIBSReten`, `vIBSMonoReten`, `adRemCBSReten`, `vCBSMonoReten`.
  - `MonofasiaRetidoAnteriormenteDomain`: `qBCMonoRet`, `adRemIBSRet`, `vIBSMonoRet`, `adRemCBSRet`, `vCBSMonoRet`.
  - `MonofasiaDiferimentoDomain`: `pDifIBS`, `vIBSMonoDif`, `pDifCBS`, `vCBSMonoDif`.
- `DevolucaoTributosDomain`: `pDevTrib`, `vDevTrib` (nunca preenchido: `getDevolucaoTributos` devolve `null`).
- `EstornoCreditoDomain`: `vIBSEstCred`, `vCBSEstCred`.
- Totais: `ValoresTotaisDomain {tribCalc}`; `TributosTotaisDomain {ISTot, IBSCBSTot}`; `ImpostoSeletivoTotalDomain {vIS}`; `IBSCBSTotalDomain {vBCIBSCBS, gIBS, gCBS, gMono, gEstornoCred}`; `IBSTotalDomain {gIBSUF, gIBSMun, vIBS, vCredPres, vCredPresCondSus}`; `IBSUFTotalDomain {vDif, vDevTrib, vIBSUF}` (e `IBSMunTotalDomain` idem); `CBSTotalDomain {vDif, vDevTrib, vCBS, vCredPres, vCredPresCondSus}`; `MonofasiaTotalDomain {vIBSMono, vCBSMono, vIBSMonoReten, vCBSMonoReten, vIBSMonoRet, vCBSMonoRet}`.

Omissão de nulos: NON_NULL em todos os `roc/*`. Um bloco nulo some do JSON. `calculoSimulado` é a exceção (primitivo).

## 13. Erros, status HTTP e códigos

### 13.1 Formato (RFC 7807, `ApiExceptionHandler.java`)

Corpo `ProblemDetail`: `type`, `title`, `status`, `detail`, `timestamp` (Instant) e `instance` (provavelmente injetado pelo Spring a partir da URI; a confirmar). `type` = `{scheme}://{host}/errors/{path}` (`HttpUtils.getBaseURL`: SEM porta e SEM context-path).

| Exceção | HTTP |
|---|---|
| `ValidacaoException` | 422 (`:101`) |
| `EntidadeNaoEncontradaException` | 404 (`:126`) |
| `CampoInvalidoException` (inclui REG-021) | 400 (`:119`) |
| `EstruturaInconsistenteException` | 400 |
| `CaptchaException` | 400 |
| `MethodArgumentNotValid` | 400; title `Campos inválidos.` |
| `HttpMessageNotReadable` | 400; detail = `getLocalizedMessage()` do Jackson (a confirmar texto); o title cai em ERRO_SISTEMA porque `ERRO_LEITURA_MENSAGEM` não existe no enum (`:64-71`) |
| `ErroInternoSistemaException` e `Exception` genérica | 500; title `Erro de sistema não previsto` |

`ProblemType.from(ex)` casa por classe exata; senão `ERRO_SISTEMA`. O enum realmente usado é `api/exceptionhandler/enumeration/ProblemType.java:78-357` (import em `ApiExceptionHandler.java:23`). O arquivo `api/exceptionhandler/ProblemType.java` (180 linhas) é um duplicado antigo sem códigos: ignorar.

`ObservabilidadeExceptionHandler` (`@Order(1)`): `ErrosCalculoException` gera 422, `type` "about:blank", title `Erros no processamento do cálculo`, detail `O cálculo contém %d erro(s).`, mais `timestamp` e `errors` (lista de `ErroDetalhe`) (`:29-44`).

### 13.2 Catálogo `CodigoErro(codigo, campoDefault, estado)` (texto exato do enum)

Fonte: `api/exceptionhandler/enumeration/ProblemType.java:78-357`. O `type` do ProblemDetail é `{base}/errors/{slug}`; `title` e `detail` abaixo são do catálogo (o `detail` real da resposta de cálculo é a mensagem da exceção, ver 13.4). Os campos `campo padrão` formam o pointer em `/observabilidade`.

| Código | Linha | Exceção | title | type (slug) | campo padrão | estado | detail do catálogo |
|---|---|---|---|---|---|---|---|
| REG-024 | `ProblemType.java:82` | CampoInvalido | Campo inválido | campo-invalido | - | INCONSISTENCIA_ENTRADA | O valor informado para o campo não é válido conforme as regras de negócio. |
| REG-001 | `ProblemType.java:87` | NcmNbsSimultaneas | NCM e NBS informadas simultaneamente | ncm-nbs-simultaneas | - | INCONSISTENCIA_ENTRADA | Apenas uma nomenclatura (NCM ou NBS) deve ser informada por item. A presença simultânea impede a classificação. |
| REG-002 | `ProblemType.java:92` | NcmNaoEncontrada | NCM não encontrada | ncm-nao-encontrada | ncm | INCONSISTENCIA_ENTRADA | O código NCM informado não foi localizado na base de nomenclaturas vigente para a data do fato gerador. |
| REG-003 | `ProblemType.java:97` | NbsNaoEncontrada | NBS não encontrada | nbs-nao-encontrada | nbs | INCONSISTENCIA_ENTRADA | O código NBS informado não foi localizado na base de nomenclaturas vigente para a data do fato gerador. |
| REG-004 | `ProblemType.java:102` | SituacaoTributariaNaoEncontrada | Situação tributária não encontrada | situacao-tributaria-nao-encontrada | cst | INCONSISTENCIA_ENTRADA | A situação tributária (CST) informada não existe na base de dados para o tributo e data do fato gerador. |
| REG-005 | `ProblemType.java:107` | ClassificacaoTributariaNaoEncontrada | Classificação tributária não encontrada | classificacao-tributaria-nao-encontrada | cClassTrib | INCONSISTENCIA_ENTRADA | A classificação tributária informada não foi localizada na base vigente para a data do fato gerador. |
| REG-006 | `ProblemType.java:104-107` | ClassificacaoTributariaNaoVinculadaSituacaoTributaria | Classificação tributária não vinculada à situação tributária | classificacao-tributaria-nao-vinculada-situacao-tributaria | cClassTrib | INCONSISTENCIA_ENTRADA | A classificação tributária informada não está vinculada à situação tributária selecionada. |
| REG-007 | `ProblemType.java:119` | Nomenclatura | Erro de nomenclatura | erro-nomenclatura | ncm | INCONSISTENCIA_ENTRADA | A nomenclatura informada apresenta inconsistência com as regras de classificação tributária vigentes. |
| REG-008 | `ProblemType.java:124` | TratamentoClassificacaoNaoEncontrado | Tratamento de classificação não encontrado | tratamento-classificacao-nao-encontrado | cClassTrib | INCONSISTENCIA_ENTRADA | Não foi encontrado tratamento de classificação tributária para os parâmetros informados. |
| REG-009 | `ProblemType.java:129` | TributacaoRegularNaoInformada | Grupo de tributação regular não informado | grupo-tributacao-regular-nao-informado | tributacaoRegular | INCONSISTENCIA_ENTRADA | O grupo de tributação regular é obrigatório para a situação tributária selecionada e não foi informado. |
| REG-010 | `ProblemType.java:134` | IncompatibilidadeSuspensao | Incompatibilidade com suspensão | incompatibilidade-suspensao | tributacaoRegular/cClassTrib | INCONSISTENCIA_ENTRADA | A classificação tributária informada é incompatível com a situação de suspensão aplicada ao item. |
| REG-011 | `ProblemType.java:139` | NcmNaoVinculada | NCM não vinculada | ncm-nao-vinculada | ncm | INCONSISTENCIA_ENTRADA | O código NCM informado não está vinculado a nenhuma classificação tributária vigente. |
| REG-012 | `ProblemType.java:144` | NbsNaoVinculada | NBS não vinculada | nbs-nao-vinculada | nbs | INCONSISTENCIA_ENTRADA | O código NBS informado não está vinculado a nenhuma classificação tributária vigente. |
| REG-013 | `ProblemType.java:149` | ImpostoSeletivoNaoInformado | Dados do Imposto Seletivo não informados | dados-imposto-seletivo-nao-informados | impostoSeletivo | INCONSISTENCIA_ENTRADA | Os dados do Imposto Seletivo são obrigatórios para a classificação tributária selecionada e não foram informados. |
| REG-014 | `ProblemType.java:154` | ImpostoSeletivoInformadoIndevidamente | Dados do Imposto Seletivo informados indevidamente | dados-imposto-seletivo-informados-indevidamente | impostoSeletivo | INCONSISTENCIA_ENTRADA | Os dados do Imposto Seletivo foram informados, mas a classificação tributária selecionada não prevê incidência. |
| REG-015 | `ProblemType.java:159` | NcmCompletoNaoInformado | NCM completo não informado | ncm-completo-nao-informado | ncm | INCONSISTENCIA_ENTRADA | O código NCM deve ser informado com todos os dígitos (completo) para a operação solicitada. |
| REG-016 | `ProblemType.java:164` | NbsCompletoNaoInformado | NBS completo não informado | nbs-completo-nao-informado | nbs | INCONSISTENCIA_ENTRADA | O código NBS deve ser informado com todos os dígitos (completo) para a operação solicitada. |
| REG-018 | `ProblemType.java:169` | MunicipioNaoPertencente | Município não pertencente à UF | municipio-nao-pertencente-uf | - | INCONSISTENCIA_ENTRADA | O município informado não pertence à UF indicada na operação. |
| REG-019 | `ProblemType.java:174` | MunicipioNaoEncontrado | Município não encontrado | municipio-nao-encontrado | - | INCONSISTENCIA_ENTRADA | O código do município informado não foi localizado na base de dados. |
| REG-020 | `ProblemType.java:179` | UfNaoEncontrada | UF não encontrada | uf-nao-encontrada | - | INCONSISTENCIA_ENTRADA | A UF informada para a operação não foi encontrada na base de dados. |
| REG-021 | `ProblemType.java:184` | DataFatoGeradorNaoInformada | Data do fato gerador não informada | fato-gerador-nao-informada | - | INCONSISTENCIA_ENTRADA | A data do fato gerador é obrigatória e não foi informada na requisição. |
| REG-022 | `ProblemType.java:189` | TributacaoRegularInformadaIndevidamente | Grupo de tributação regular informado indevidamente | grupo-tributacao-regular-informado-indevidamente | tributacaoRegular | INCONSISTENCIA_ENTRADA | O grupo de tributação regular foi informado, mas a situação tributária selecionada não o exige. |
| REG-023 | `ProblemType.java:194` | ErroGenericoValidacao | Erro genérico de validação | erro-generico-validacao | - | INCONSISTENCIA_ENTRADA | Erro de validação que não se enquadra em nenhuma categoria específica. |
| REG-025 | `ProblemType.java:199` | BaseCalculoNaoInformada | Base de cálculo não informada | base-calculo-nao-informada | baseCalculo | INCONSISTENCIA_ENTRADA | A base de cálculo de CBS e IBS é obrigatória quando o grupo do Imposto Seletivo não é informado. |
| REG-026 | `ProblemType.java:204` | BaseCalculoInconsistente | Base de cálculo inconsistente | base-calculo-inconsistente | baseCalculo | INCONSISTENCIA_ENTRADA | A base de cálculo de CBS e IBS informada difere da soma da base de cálculo do Imposto Seletivo com o Imposto Seletivo informado. |
| REG-027 | `ProblemType.java:209` | BaseCalculoMenorBaseCalculoImpostoSeletivo | Base de cálculo menor que a base de cálculo do Imposto Seletivo | base-calculo-menor-base-calculo-imposto-seletivo | baseCalculo | INCONSISTENCIA_ENTRADA | A base de cálculo de CBS e IBS informada é menor que a base de cálculo do Imposto Seletivo. |
| REG-028 | `ProblemType.java:215` | TipoDfeNaoEncontrado | Tipo de documento fiscal não encontrado | tipo-documento-fiscal-nao-encontrado | tpDoc | INCONSISTENCIA_ENTRADA | O tipo de documento fiscal (tpDoc) informado na operação não existe ou está fora de vigência na data do fato gerador. |
| REG-029 | `ProblemType.java:220` | ClassificacaoTributariaNaoVinculadaTipoDfe | Classificação tributária não vinculada ao tipo de documento | classificacao-tributaria-nao-vinculada-tipo-documento | cClassTrib | INCONSISTENCIA_ENTRADA | A classificação tributária informada não possui vínculo vigente com o tipo de documento fiscal (tpDoc) da operação. |
| REG-030 | `ProblemType.java:226` | NomenclaturaIncompativelTipoDfe | Nomenclatura incompatível com o tipo de documento | nomenclatura-incompativel-tipo-documento | - | INCONSISTENCIA_ENTRADA | A nomenclatura informada (NCM ou NBS) não é aceita para a classificação tributária no tipo de documento fiscal (tpDoc) da operação. |
| REG-031 | `ProblemType.java:231` | NomenclaturaNaoPermitidaTipoDfe | Nomenclatura não permitida para o tipo de documento | nomenclatura-nao-permitida-tipo-documento | - | INCONSISTENCIA_ENTRADA | O tipo de documento fiscal (tpDoc) da operação não admite o preenchimento de NCM ou NBS. |
| REG-032 | `ProblemType.java:236` | ImpostoSeletivoNaoAdmitidoTipoDfe | Imposto Seletivo não admitido pelo tipo de documento | imposto-seletivo-nao-admitido-tipo-documento | impostoSeletivo | INCONSISTENCIA_ENTRADA | O NCM/NBS informado é tributado pelo Imposto Seletivo, mas o tipo de documento fiscal (tpDoc) da operação não admite Imposto Seletivo. |
| REG-033 | `ProblemType.java:241` | NomenclaturaObrigatoriaNaoInformada | Nomenclatura obrigatória não informada | nomenclatura-obrigatoria-nao-informada | - | INCONSISTENCIA_ENTRADA | A classificação tributária possui anexo com NCM e NBS aplicáveis e exige o preenchimento de um deles, completo, para o tipo de documento fiscal (tpDoc) da operação. |
| REG-034 | `ProblemType.java:246` | BaseCalculoComponentesInconsistente | Base de cálculo inconsistente | base-calculo-inconsistente | baseCalculo | INCONSISTENCIA_ENTRADA | A base de cálculo declarada no item diverge da base calculada a partir dos componentes informados |
| REG-035 | `ProblemType.java:251` | AliquotaImpostoSeletivoNaoInformada | Alíquota do Imposto Seletivo não informada | aliquota-imposto-seletivo-nao-informada | aliquotasNominais/impostoSeletivo | INCONSISTENCIA_ENTRADA | A NCM/NBS possui incidência do Imposto Seletivo, mas a alíquota ainda não foi definida em lei e não foi informada pelo usuário. |
| REG-036 | `ProblemType.java:256` | AliquotasNominaisInformadasIndevidamente | Alíquotas nominais informadas indevidamente | aliquotas-nominais-informadas-indevidamente | aliquotasNominais | INCONSISTENCIA_ENTRADA | As alíquotas nominais não podem ser informadas para fato gerador anterior a 01/01/2027, pois a calculadora resolve as alíquotas vigentes. |
| REG-037 | `ProblemType.java:261` | AliquotasNominaisNaoInformadas | Alíquotas nominais não informadas | aliquotas-nominais-nao-informadas | aliquotasNominais | INCONSISTENCIA_ENTRADA | As alíquotas nominais (cbs, ibsEstadual e ibsMunicipal) devem ser informadas para fato gerador a partir de 01/01/2027. |
| CAL-001 | `ProblemType.java:268` | AliquotaNaoEncontrada | Alíquota não encontrada | aliquota-nao-encontrada | - | FALHA_TECNICA | Não foi possível localizar a alíquota aplicável para os parâmetros tributários informados. |
| CAL-002 | `ProblemType.java:273` | AliquotaPadraoNaoEncontrada | Alíquota padrão não encontrada | aliquota-padrao-nao-encontrada | - | FALHA_TECNICA | A alíquota padrão (de referência) não foi encontrada na base para o tributo e período informados. |
| CAL-003 | `ProblemType.java:278` | AliquotaReferenciaNaoEncontrada | Alíquota de referência não encontrada | aliquota-referencia-nao-encontrada | - | FALHA_TECNICA | A alíquota de referência necessária para o cálculo não está disponível na base de dados. |
| CAL-004 | `ProblemType.java:283` | AliquotaAdRemNaoEncontrada | Alíquota ad rem não encontrada | aliquota-ad-rem-nao-encontrada | - | FALHA_TECNICA | A alíquota ad rem (valor fixo por unidade) não foi localizada para o produto e período informados. |
| CAL-005 | `ProblemType.java:288` | AliquotaNegativa | Alíquota negativa | aliquota-negativa | - | FALHA_TECNICA | O cálculo resultou em uma alíquota negativa, o que indica inconsistência nos parâmetros tributários. |
| CAL-006 | `ProblemType.java:293` | TipoAliquotaDesconhecido | Tipo de alíquota desconhecido | tipo-aliquota-desconhecido | - | FALHA_TECNICA | O tipo de alíquota retornado pela base de dados não é reconhecido pelo sistema. |
| CAL-007 | `ProblemType.java:298` | ErroFaltaImplementacao | Classificação tributária em desenvolvimento | erro-falta-implementacao | cClassTrib | NAO_IMPLEMENTADO | A classificação tributária informada ainda não possui implementação completa no sistema. |
| CAL-008 | `ProblemType.java:303` | ErroAvaliadorExpressaoAritmetica | Erro no avaliador de expressão aritmética | erro-avaliador-expressao | - | FALHA_TECNICA | Ocorreu um erro ao avaliar a expressão aritmética utilizada no cálculo do tributo. |
| CAL-009 | `ProblemType.java:308` | TratamentoTributarioNaoEncontrado | Tratamento tributário não encontrado | tratamento-tributario-nao-encontrado | - | FALHA_TECNICA | O tratamento tributário aplicável não foi localizado para a combinação de parâmetros informada. |
| CAL-010 | `ProblemType.java:313` | PercentualReducaoNaoEncontrado | Percentual de redução não encontrado | percentual-reducao-nao-encontrado | - | FALHA_TECNICA | O percentual de redução de alíquota previsto para a classificação não foi encontrado na base. |
| CAL-011 | `ProblemType.java:318` | FundamentacaoClassificacaoNaoEncontrada | Fundamentação não encontrada | fundamentacao-nao-encontrada | - | FALHA_TECNICA | A fundamentação legal para a classificação tributária não foi localizada na base de dados. |
| CAL-012 | `ProblemType.java:323` | TributoSituacaoTributariaNaoEncontrado | Tributo/situação tributária não encontrado | tributo-situacao-tributaria-nao-encontrado | - | FALHA_TECNICA | A combinação de tributo e situação tributária informada não foi localizada na base. |
| CAL-999 | `ProblemType.java:328` | ErroInternoSistema | Erro interno do sistema | erro-interno-de-sistema | - | FALHA_TECNICA | Erro interno inesperado durante o processamento do cálculo. Contate o suporte se o problema persistir. |

Observação: REG-022 é código morto (ver seção 5, item 6) e REG-017 não existe no catálogo. Não há entrada para REG-017.

### 13.2.1 Entradas sem código de erro (mesmo arquivo)

| Enum | Linha | title | type (slug) |
|---|---|---|---|
| FormaAplicacaoNaoDefinidaException | `ProblemType.java:335` | Forma de Aplicação de Percentual não definida | forma-aplicacao-percentual-nao-definida |
| ErroXmlException | `ProblemType.java:338` | Erro de validação de XML | erro-xml |
| NegocioException | `ProblemType.java:341` | Violação de regra de negócio | erro-negocio |
| CaptchaException | `ProblemType.java:344` | Erro de Captcha | erro-captcha |
| MethodArgumentTypeMismatchException | `ProblemType.java:347` | Tipo de argumento inválido | tipo-argumento-invalido |
| SiglaDFeNaoEncontradaException | `ProblemType.java:350` | Sigla DFe não reconhecida | sigla-dfe-nao-reconhecida |
| PlataformaDownloadNaoEncontradaException | `ProblemType.java:353` | Plataforma de download não encontrada | plataforma-download-nao-encontrada |
| Exception | `ProblemType.java:356` | Erro de sistema não previsto | erro-de-sistema-nao-previsto |

### 13.3 Validação por anotação (VAL-xxx, `CodigoValidacao.java:18-65`)

NotNull 001, NotBlank 002, NotEmpty 003, Size 004, Min 005, Max 006, DecimalMin 007, DecimalMax 008, Pattern 009, Digits 010, Email 011, Positive 012, PositiveOrZero 013, AssertTrue 014, AssertFalse 015, demais 000.

### 13.4 Mensagens das exceções de domínio (texto exato; `%s`, `%d` via `String.format`)

| Classe (`domain/service/exception/`) | Linha | Mensagem (`message`) |
|---|---|---|
| AliquotaAdRemNaoEncontradaException | `:16` | Alíquota ad rem não encontrada para NCM %s e data %s (idTributo: %s) |
| AliquotaImpostoSeletivoNaoInformadaException | `:16` | A alíquota do Imposto Seletivo deve ser informada em aliquotasNominais.impostoSeletivo para %s %s e data %s, pois ainda não foi definida em lei |
| AliquotaNaoEncontradaException | `:16` | Alíquota de referencia ou padrão não encontrada para o tributo com id %s, UF %s, município %s e data %s |
| AliquotaNegativaException | `:14` | Alíquota não pode ter valor negativo |
| AliquotaNegativaException | `:15` | Alíquota de referência não pode ter valor negativo |
| AliquotaNegativaException | `:16` | Alíquota padrão não pode ter valor negativo |
| AliquotaNegativaException | `:17` | Alíquota aplicável resultante não pode ter valor negativo |
| AliquotaPadraoNaoEncontradaException | `:14` | Alíquota padrão não encontrada |
| AliquotaReferenciaNaoEncontradaException | `:16` | Alíquota de referência não encontrada |
| AliquotaReferenciaNaoEncontradaException | `:17` | Alíquota de referência não encontrada para o tributo com id %s e data %s |
| AliquotasNominaisInformadasIndevidamenteException | `:14` | As alíquotas nominais não podem ser informadas para operações com fato gerador anterior a 01/01/2027, pois a calculadora resolve as alíquotas vigentes |
| AliquotasNominaisNaoInformadasException | `:14` | As alíquotas nominais (os três campos cbs, ibsEstadual e ibsMunicipal) devem ser informadas para operações com fato gerador a partir de 01/01/2027 |
| BaseCalculoComponentesInconsistenteException | `:15` | A base de cálculo declarada (%s) diverge da base calculada a partir dos componentes informados (%s) |
| BaseCalculoComponentesInconsistenteException | `:16` | REG-034 |
| BaseCalculoInconsistenteException | `:15` | A base de cálculo de CBS e IBS informada %s difere da soma da base de cálculo do Imposto Seletivo %s com o Imposto Seletivo informado %s |
| BaseCalculoMenorBaseCalculoImpostoSeletivoException | `:15` | A base de cálculo de CBS e IBS informada %s é menor que a base de cálculo do Imposto Seletivo %s |
| BaseCalculoNaoInformadaException | `:13` | A base de cálculo de CBS e IBS deve ser informada quando o grupo do Imposto Seletivo não é informado |
| ClassificacaoTributariaNaoEncontradaException | `:15` | Classificação tributária não encontrada para código %s e data %s (%s) |
| ClassificacaoTributariaNaoEncontradaException | `:16` | Classificação tributária não encontrada para id %s |
| ClassificacaoTributariaNaoVinculadaSituacaoTributariaException | `:13` | Classificação tributária (cClassTrib) de código %s não está vinculada à situação tributária (CST) de código %s (%s) |
| ClassificacaoTributariaNaoVinculadaTipoDfeException | `:13` | Classificação Tributária de código %s não vinculada ao tipo de documento fiscal (tpDoc) %d (%s) |
| DataFatoGeradorNaoInformadaException | `:15` | A data do fato gerador não foi informada. |
| ErroAvaliadorExpressaoAritmeticaException | `:13` | Erro na avaliação de expressão aritmética (%s) |
| ErroFaltaImplementacaoException | `:13` | A classificação tributária %s ainda não possui tratamento tributário implementado na Calculadora. Essa funcionalidade está prevista no roadmap e será disponibilizada em versão futura. |
| ErroXmlException | `:13` | Erro na validação do XML: %s |
| FormaAplicacaoNaoDefinidaException | `:13` | Forma de aplicação da alíquota própria não definida |
| FormaAplicacaoNaoTratadaException | `:13` | Forma de aplicação da alíquota própria não tratada |
| FundamentacaoClassificacaoNaoEncontradaException | `:15` | Fundamentação legal não encontrada para classificação tributária de id %s e data %s |
| ImpostoSeletivoInformadoIndevidamenteException | `:15` | Dados do Imposto Seletivo informados indevidamente para NCM %s e data %s |
| ImpostoSeletivoNaoAdmitidoTipoDfeException | `:14` | O tipo de documento fiscal (tpDoc) %d não admite Imposto Seletivo, exigido para %s de código %s |
| ImpostoSeletivoNaoInformadoException | `:15` | Dados do Imposto Seletivo devem ser informados para %s %s e data %s |
| IncompatibilidadeSuspensaoException | `:13` | Classificação tributária (cClassTrib) %s e situação tributária (CST) %s incompatíveis com suspensão |
| IndicadorOperacaoNaoEncontradoException | `:15` | Indicador de operação '%s' não encontrado para a data %s |
| MunicipioNaoEncontradoException | `:13` | Município de código %d não encontrado |
| MunicipioNaoPertencenteException | `:13` | Município de código %d não pertence à UF de sigla %s |
| NbsCompletoNaoInformadoException | `:13` | NBS completo não informado |
| NbsNaoEncontradaException | `:15` | NBS de código %s não encontrada para a data %s |
| NbsNaoVinculadaException | `:13` | NBS de código %s não vinculada à Classificação Tributária de código %s (%s) |
| NcmCompletoNaoInformadoException | `:13` | NCM completo não informado |
| NcmNaoEncontradaException | `:15` | NCM de código %s não encontrada para a data %s |
| NcmNaoVinculadaException | `:13` | NCM de código %s não vinculada à Classificação Tributária de código %s (%s) |
| NcmNbsSimultaneasException | `:13` | Não é permitido informar NCM e NBS simultaneamente para um item |
| NomenclaturaIncompativelTipoDfeException | `:14` | %s não permitida para a Classificação Tributária de código %s no tipo de documento %s |
| NomenclaturaNaoPermitidaTipoDfeException | `:14` | NCM/NBS não permitido para a Classificação Tributária de código %s no tipo de documento %s |
| NomenclaturaObrigatoriaNaoInformadaException | `:14` | A Classificação Tributária de código %s exige NCM ou NBS completo para o tipo de documento %s |
| PercentualReducaoNaoEncontradoException | `:15` | Percentual de redução não encontrado para classificação tributária com id %s e data %s |
| PlataformaDownloadNaoEncontradaException | `:13` | Plataforma de download '%s' não encontrada. Plataformas disponíveis: %s |
| SiglaDFeNaoEncontradaException | `:10` | Sigla DFe inválida: %s |
| SituacaoTributariaNaoEncontradaException | `:15` | Situação tributária (CST) não encontrada para código %s e data %s (%s) |
| TipoAliquotaDesconhecidoException | `:13` | Tipo de alíquota (%s) desconhecido para cClassTrib %s e CST %s |
| TipoDfeNaoEncontradoException | `:15` | Tipo de documento fiscal (tpDoc) de código %d não encontrado ou fora de vigência na data %s |
| TratamentoClassificacaoNaoEncontradoException | `:15` | Tratamento tributário não encontrado para classificação tributária com id %s e data %s |
| TratamentoTributarioNaoEncontradoException | `:13` | Tratamento tributário com id %s não encontrado |
| TributacaoRegularInformadaIndevidamenteException | `:13` | Dados da tributação regular informados indevidamente para cClassTrib %s e CST %s |
| TributacaoRegularNaoInformadaException | `:13` | Dados da tributação regular devem ser informados para cClassTrib %s e CST %s |
| TributoSituacaoTributariaNaoEncontradoException | `:15` | Tributo com id s% não encontrado para situação tributária com id %s e data %s |
| UfNaoEncontradaException | `:13` | UF de sigla %s não encontrada |

Casos especiais:
- `AliquotaNegativa`: usa a mensagem conforme o argumento "referencia", "padrao" ou "aplicavel"; padrão "Alíquota não pode ter valor negativo".
- `AliquotaReferenciaNaoEncontrada`: duas formas (com e sem id/data).
- `TributoSituacaoTributariaNaoEncontrada` (arquivo `TributoSituacaoTributariaNaoEncontradoException`): o formato tem `s%` no lugar de `%s` (`Tributo com id s% não encontrado...`). Com `String.format`, `% n` é uma conversão inválida (flag espaço com `n`), então construir a exceção provavelmente lança `FormatFlagsConversionMismatchException`/`IllegalFormatException` e vira HTTP 500 em vez de CAL-012. A confirmar rodando o Java; o port deve decidir se replica o 500.
- Mensagens `ErroGenericoValidacao` (REG-023) literais em `ProcessamentoItemService.java`: `:352-353` "A base de cálculo do Imposto Seletivo calculada a partir dos componentes é negativa"; `:367-368` "A base de cálculo calculada a partir dos componentes é negativa"; `:407` "A base de cálculo do Imposto Seletivo deve ser informada quando o grupo de Imposto Seletivo é informado"; `:431` "A quantidade do Imposto Seletivo deve ser informada para alíquota ad rem"; `:434` "A quantidade do Imposto Seletivo deve ser maior do que zero para alíquota ad rem"; `:437` "A unidade de medida do Imposto Seletivo deve ser informada para alíquota ad rem"; `:445` "A quantidade do item deve ser maior do que zero"; `:516-517` "A unidade de medida do Imposto Seletivo deve ser informada quando a alíquota ad rem é informada pelo usuário".
- `AliquotaAdValoremServicoService.java:44` e `:62`: "Consulta retornou múltiplos valores quando apenas um era esperado." (REG-023).
- `CalculoCbsIbsService.java:541`: "Alíquota uniforme setorial não encontrada em " + data; `:551`: "Alíquota fixa não encontrada em " + data (ambos REG-023, pois são `ErroGenericoValidacaoException`).
- `BaseCalculoUnificadaService.java:44-46`: `CampoInvalidoException` "Tipo de documento deve ser 55 (NF-e) ou 65 (NFC-e)".
- `NomenclaturaException` usa a mensagem recebida (`String.format(mensagem)`); `ErroFaltaImplementacaoException(String)` formata a mensagem fixa com o cClassTrib, e o construtor com varargs formata a mensagem recebida (usado em `TipoDfeService` para NFEABI/DERE).

## 14. Endpoint de observabilidade

`domain/service/ObservabilidadeService.java` (226 linhas), `collector/ItemCollector.java`.
- Não usa `@Valid`. `validarCamposGlobais`: Bean Validation sobre `OperacaoInput` ignorando propriedades `itens[...]`; qualquer violação gera `ErrosCalculoException` (422). `ErroDetalhe`: `type = baseURL + "/calculadora/observabilidade/erros?codigo=" + code` (SEM `/api` aqui; COM `/api` em `ItemCollector.java:59`, inconsistência), `title`, `code`, `pointer = "#/" + campo` (`[n]` vira `/n`, `.` vira `/`), `detail = "Campo '%s' %s, recebido: '%s'"`.
- Erros de negócio globais (UF, município, data, tpDoc): `catch (Exception)`; `ItemCollector(-1)` gera `ErrosCalculoException` com pointer `#/itens/-1`.
- Itens em virtual threads. Para cada item: Bean Validation (códigos VAL, pointer `#/itens/{i}/{campo}`); havendo violação, o item não é calculado. Senão `processarItem`; exceção vira `ErroDetalhe` via `ProblemType`; exceção sem `codigoErro` vira CAL-999 / FALHA_TECNICA com pointer `#/itens/{index}`.
- `ItemCollector.addErro` com `codigoErro`: estado = `codigoErro.estado()`; pointer = `#/itens/{i}` + (`/{campoDefault}` se houver); detail = `ex.getMessage()`.
- `nObj = numero ?? (índice + 1)`. `estadoItem` = CALCULADO ou CALCULO_SIMULADO (`aliquotasNominais != null`, `ObservabilidadeService.java:172`); demais estados: NAO_IMPLEMENTADO, INCONSISTENCIA_ENTRADA, FALHA_TECNICA.
- `total` só considera itens CALCULADO e CALCULO_SIMULADO; `null` se nenhum.
- Ordem de saída: `oper`, `objetos`, `total`; item: `nObj`, `estadoItem`, `tribCalc`, `erros`. Não preenche `calculoSimulado`.
- HTTP: 200 mesmo com itens inconsistentes (teste `ObservabilidadeControllerTest:40-60` com 6 itens). Erros globais: 422.
- Hibernate Validator: texto das mensagens depende do locale (a confirmar).

## 15. Tratamentos tributários no banco (inventário de expressões JEXL)

Origem: `flyway/sql/criacao/B0001__sistema_tributario_completo.sql` (INSERT próximo da linha 28967) e `flyway/sql/manutencao/V00xx`. Banco gerado localmente executando B0001 e V0002 a V0059 em ordem (43 tratamentos, 193 classificações). O banco real `calculadora-pro.db` NÃO existe no repositório (precisa ser gerado pelo Flyway; `flyway/flyway-pro.conf`, `README`).

Colunas de `TRATAMENTO_TRIBUTARIO` (`domain/model/entity/TratamentoTributario.java`): expressões de alíquota, alíquota efetiva, base de cálculo, tributo calculado, tributo devido, percentual de diferimento, valor de diferimento; flags `inIncompativelComSuspensao`, `inExigeGrupoDesoneracao`, `inPossuiPercentualReducao`, `inPossuiAjuste`, `inPossuiRedutor`, `inPossuiMonofasia`; vigência.

Conjunto fechado de expressões distintas (operadores usados: `+ - * /`, parênteses, literais numéricos, nomes de variável):

| Campo | Expressões |
|---|---|
| alíquota | `aliquota`; `0`; `aliquotaAdRemPrincipal`; `(1-pBio)*aliquotaAdRemPrincipal+pBio*aliquotaAdRemSecundaria`; vazio |
| alíquota efetiva | `aliquota*(1-percentualReducao)*(1-pRedutorCompraGov/100)`; `aliquota`; `aliquotaAdRemSecundaria`; `0`; vazio |
| base de cálculo | `baseCalculoInformada-impostoSeletivoInformado+impostoSeletivoCalculado`; `baseCalculoInformada`; `baseCalculoInformada*0.5`; `(baseCalculoInformada-impostoSeletivoInformado+impostoSeletivoCalculado)*(1-100/100)`; `quantidade`; `0` |
| tributo calculado | `baseCalculo*aliquotaEfetiva`; `baseCalculo*aliquotaAdValorem+quantidade*aliquotaAdRem`; `quantidade*aliquotaAdRemPrincipal`; `(variacaoPontoPercentual/100)*quantidade*(pBio/(1-pBio))*aliquotaAdRemSecundaria`; `0` |
| tributo devido | `tributoCalculado`; `(pBio/(1-pBio))*quantidade*aliquotaAdRemSecundaria`; `quantidade*aliquotaAdRemPrincipal*(1-percentualDiferimento)`; `quantidade*aliquota`; `0`; vazio |
| % diferimento | `1.00` (tratamentos 20 e 21); vazio nos demais |
| valor diferimento | `tributoCalculado*1.00` (20 e 21); vazio nos demais |

Mapa dos 43 tratamentos (flags: S=incompat. suspensão, D=exige desoneração, R=% redução, A=ajuste, M=monofasia): todos têm R=1. S=1 e D=1 só no 22 (Suspensão). D=1 também em 38, 39 e 41. A=1 em 23-31, 33-37, 41 e 42. M=1 em 23-28 e 41. Tratamentos 1 e 2 são do IS. Tratamento 17 usa `baseCalculoInformada*0.5` (redução de base); 40 usa `(...)*(1-100/100)` (base zero); 41 usa `quantidade` como base; 42 zera tudo. Tratamentos 3 a 21, 29 a 37, 43 compartilham as expressões "padrão" (alíquota `aliquota`, efetiva com redução e redutor, base `baseCalculoInformada-impostoSeletivoInformado+impostoSeletivoCalculado`, calculado `baseCalculo*aliquotaEfetiva`, devido `tributoCalculado`).

Tipos de alíquota por classificação (`CLTR_TIPO_ALIQUOTA`): Padrão 62; Sem alíquota 82; Alíquotas Combinadas (IS) 29; Uniforme setorial 8; Fixa 7; Uniforme nacional (referência) 5.

Situações tributárias relevantes (`SITUACAO_TRIBUTARIA`, flags `SITR_IND_G*`): `gIBSCBS` = 1 para 000, 010, 011, 200, 220, 221, 222, 510, 515, 550, 830; `gIBSCBSMono` = 1 só para 620; `gRed` = 1 para 011, 200, 515; `gDif` = 1 para 510 e 515; 800 (transfCred), 810 (ZFM), 811 (ajuste) e demais sem grupo. `TRIBUTO`: 1 IS (início 2027-01-01), 2 CBS, 3 IBSUF, 4 IBSMun (início 2026-01-01).

Parâmetros de data/versão atuais: redutor compra gov = 0 (2026+); transferência CBS (seção 8); referência 2026 (seção 7.1). O comportamento para 2027 em diante depende de alíquotas nominais informadas ou de cargas futuras de `ALIQUOTA_PADRAO`.

## 16. NFS-e: POST /api/calculadora/nfse/base-calculo

`NfseController.java:60-68` e `domain/service/nfse/NfseService.java:62-94` (helpers `:263-312`). `@RequestBody NfseBaseCalculoInput` SEM `@Valid`: as anotações do input não valem. `anoFatoGerador` ou `valorServico` nulos geram NPE (HTTP 500); valores negativos não são barrados.

Entrada `NfseBaseCalculoInput`: `anoFatoGerador`, `valorServico`, `descontoIncondicional`, `vCalcReeRepRes`, `vCalcDedRedIBSCBS`, `iss`, `pis`, `cofins` (nessa ordem em `api/model/input/nfse/NfseBaseCalculoInput.java`; cada um com padrão ZERO). Um `null` explícito no JSON sobrescreve o padrão (campos com setter) e causa NPE na soma.

Sequência:
1. `ano < 2026`: `CampoInvalidoException` (400, REG-024), `O ano do fato gerador deve ser 2026 ou superior`.
2. `ano >= 2027` e `pis` ou `cofins` diferente de 0: `CampoInvalido` `Os seguintes campos não podem ser informados a partir de 2027: COFINS, PIS` (nomes em ordem alfabética, listando só os violados).
3. `ano >= 2033` e `iss != 0`: mesmo padrão com 2033.
4. `baseCalculo = valorServico - (descontoIncondicional + vCalcReeRepRes + vCalcDedRedIBSCBS + pis + cofins + iss)`, aritmética simples sem reescalar.
5. Negativa: `CampoInvalido` `Base de cálculo não pode ser negativa. Valores que não integram a base são maiores que o valor do serviço.`

Saída: `{ "baseCalculo": <número JSON> }` (BigDecimal padrão do Jackson, sem serializer; mantém a escala do resultado; a confirmar se vem como número e não string: nenhum serializer de `config/serializer` é aplicado, por isso número). Notação científica do Jackson para BigDecimal é possível em escalas negativas (a confirmar `WRITE_BIGDECIMAL_AS_PLAIN`).

Fora do escopo (rotas vizinhas): `/base-calculo/*` (IS, CIBS, unificada, unificada NFS-e com códigos E1302, E0436, E1534, LEIAUTE-XTP, EXXX-REGAP, EXXX-LOC-SN, BASE-NEGATIVA) e demais rotas NFS-e (indicador-operacao, local-operacao, locais, situacoes-classificacoes).

## 17. Oráculo de testes (goldens)

- `src/test/resources/entradas/**` (calculoscorretos, validacoes, tpdoc, indicadores, compras-governamentais, observabilidade), `src/test/resources/roc/*.json`, `src/test/resources/saidas/Teste_Varios_Itens.json`.
- Classes: `src/test/java/br/gov/serpro/rtc/testesintegracao/**` (ex.: `CompraGovControllerArquivoTest`, `ObservabilidadeControllerTest`, `ObservabilidadeErroGlobalControllerTest`).
- ADRs: `docs/adr` (ADR001 expressões, ADR003 precisão numérica, ADR007 erros). `CHANGELOG.md`: alíquota nominal tem precedência; com alíquota IBS informada o grupo de tributação regular não se aplica.
- Estratégia: o port só é válido se reproduzir byte a byte os `*_output_*.json`. Rodar o Java (com banco gerado pelo Flyway) para gerar pares adicionais de entrada e saída é a forma segura de fechar os itens "a confirmar".

## 18. Armadilhas e comportamentos não determinísticos

1. `parallelStream` e `CompletableFuture`: qual erro prevalece com vários falhando.
2. Diferimento subtrai `vDif` duas vezes (`CalculoCbsIbsService.java:445-446`).
3. `getTributacaoRegularIBSUF` devolve `null` e descarta o grupo vindo do CBS (`CalculoTributoService.java:428-441`).
4. Vínculo CST x cClassTrib só é checado se `ncm` ou `nbs` vem informado (`ProcessamentoItemService.java:583-598`).
5. Itens são mutados (`quantidade`, `unidade`, `impostoSeletivo.baseCalculo`) antes dos cálculos seguintes.
6. Escala BigDecimal afeta texto: `movePointRight`, `toString` da memória de cálculo, `1E-8`.
7. Total soma valores não arredondados.
8. `ErroDetalhe.type` com e sem `/api`; `getBaseURL` sem porta.
9. `NfseController` sem `@Valid`; `ObservabilidadeController` sem `@Valid`.
10. Datas no SQLite como TEXT `yyyy-MM-dd` comparadas lexicograficamente (`date_class=TEXT&date_string_format=yyyy-MM-dd`).
11. Duplicata `ProblemType` em dois pacotes.
12. Typo `id s%` na mensagem de `TributoSituacaoTributariaNaoEncontradoException`.
14. REG-026 e REG-034 compartilham o slug `base-calculo-inconsistente` (`ProblemType.java`), logo o mesmo `type` URI.
13. Mensagem de `HttpMessageNotReadable` é texto do Jackson (replicar exatamente em Rust é impraticável; decidir o que o port promete).

## 19. Pendências "a confirmar" (resumo)

- Semântica exata dos literais e da aritmética do JEXL (seção 3).
- Presença de `instance` no ProblemDetail; locale das mensagens do Bean Validation.
- Qual linha de `VERSAO_BASE_DADO` alimenta `X-CALC-DB-VERSION`.
