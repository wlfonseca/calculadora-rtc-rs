# Regras do motor de cálculo do regime regular (Java v1.6.1)

Documento de especificação para o port em Rust. Fonte: `/private/tmp/claude-501/s/235483886153/scratchpad/rtc2/regular` (somente leitura).

## 0. Convenções deste documento

- Caminho abreviado `R/` = `src/main/java/br/gov/serpro/rtc/`. Toda citação é `arquivo:linha` relativa a `R/`.
- Os números de linha vieram da leitura do código; onde só aparece o arquivo, a regra vale para o arquivo inteiro (classes pequenas).
- "a confirmar" = não foi possível provar só pela leitura; diz-se o que falta.
- [revisado] As seções 1, 9.2, 12, 13 e 16 foram conferidas contra o Java e contra o serviço Java real (v1.6.1, banco V0059, 18/12/2026) por chamadas de cálculo/GET. Os trechos marcados "[revisado]" trazem correção ou confirmação por execução; os corpos de erro citados com "capturado" são respostas reais.
- Nada foi compilado nem executado pelo autor original (o Java não rodou na primeira apuração). As tabelas do banco da seção 15 foram obtidas executando os scripts Flyway em um SQLite local (cópia em scratchpad).
- Não há código Rust aqui.

## 1. Visão geral e endpoints

Contexto: Spring Boot 3.5.16, Java 21, `server.servlet.context-path: /api` (`application-offline.yml`). Todas as rotas abaixo ficam sob `/api`.

| Método e rota | Controller | Observação |
|---|---|---|
| POST `/api/calculadora/regime-geral` | `api/controller/CalculadoraTributoController.java:40-59` | `@Valid OperacaoInput` |
| POST `/api/calculadora/observabilidade/regime-geral` | `api/controller/ObservabilidadeController.java:42-59` | SEM `@Valid`; valida à mão e acumula erros |
| GET `/api/calculadora/observabilidade/erros?codigo=` | `ObservabilidadeController.java:62-67` | [revisado] devolve `{"codigo","titulo","descricao"}` (nessa ordem) para código REG/CAL (`ProblemType.fromCodigo`) ou VAL (`CodigoValidacao`), via `domain/service/ErroService.java`; código desconhecido: 404 com corpo VAZIO (capturado); sem o parâmetro: 400 `{"type":"about:blank","title":"Bad Request","status":400,"detail":"Required parameter 'codigo' is not present.","instance":"/api/calculadora/observabilidade/erros"}` (capturado; sem `timestamp`) |
| POST `/api/calculadora/nfse/base-calculo` | `api/controller/NfseController.java:60-68` | [revisado] a bean validation VALE: o `@Valid` está no parâmetro da interface `api/openapi/controller/NfseControllerOpenApi.java:69` (herdado pelo controller). O controller concreto não tem `@Valid`, mas o Spring 6 herda a anotação do parâmetro da interface. Confirmado por execução (seção 16) |

Cabeçalhos de resposta do cálculo (`CalculadoraTributoController`) [revisado: o endpoint de observabilidade `POST /observabilidade/regime-geral` emite os MESMOS cabeçalhos, `ObservabilidadeController.java:46-58`; respostas de erro não os emitem]:
- `X-CALC-APP-VERSION` e `X-CALC-DB-VERSION` (`domain/service/VersaoAplicacaoService.java:24-28`, nessa ordem; no fio saem em minúsculas: `x-calc-app-version`, `x-calc-db-version`). [revisado] APP = `info.app.version` (`@project.version@` = `1.6.1`, `application-offline.yml:1-3`; se ausente `unknown`). DB = `VersaoBaseDadosService.getUltimaVersao()` (`@Cacheable`), que usa `findTopByOrderByIdDesc()` (linha de MAIOR `VRBD_ID`), campo `numeroVersao` = coluna `VRBD_VERSAO_BASE_DADO` (`domain/model/entity/VersaoBaseDados.java:40`). Sem linha: `IllegalStateException("Nenhuma versão de base de dados encontrada")` (500). Capturado: `x-calc-app-version: 1.6.1`, `x-calc-db-version: V0059`.
- `x-warning-dados-simulados`, com o inteiro do enum `TipoWarningDadosSimulados` (`String.valueOf(valor)`), só quando não nulo (seção 9), depois dos dois X-CALC. Capturado: data 2027 com alíquotas nominais gerou `x-warning-dados-simulados: 6`; data 2026 com CST `010` gerou `5`; data 2026 com CST `000` não gerou o cabeçalho. O aviso é calculado DEPOIS do cálculo: se o cálculo lança erro, não há cabeçalho nenhum.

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
- [revisado, executado no Java real] Regra do `BigDecimal.toString()` que aparece na memória: usa notação científica quando `scale > 0` e o expoente ajustado (`-scale + (nº de dígitos do não escalonado - 1)`) é menor que -6. Para valores em escala 8 isso vale quando o não escalonado tem menos de 3 dígitos. Exemplos observados: base zero em escala 8 sai `R$ 0E-8` (não `0.00000000`); `0.01` em escala 8 sai `0.01000000` (não científico); `0.00000001` sairia `1E-8`; `0.00000099` sairia `9.9E-7`; `0.00000100` sai `0.00000100`. Aliquotas depois de `movePointRight(2)` (escala 6) com valor 0 saem `0.000000` (ajustado -6, não científico). O port precisa de um `toString` que reproduza essa regra.

## 3. Avaliador de expressões (JEXL)

Fonte: `domain/service/calculotributo/AvaliadorExpressaoAritmetica.java`.

- Engine JEXL 3.5.0, sandbox vazio, `strict(true)`, cache 512.
- Aritmética customizada `BigDecimalArithmetic`: divisão = `left.divide(right, MathContext.DECIMAL128)`; divisão por zero lança `ArithmeticException("Division by zero")`; `toBigDecimal`: `Number` via `new BigDecimal(n.toString())`, outro tipo lança exceção.
- `evaluate(expr, vars, escala)` (`:80`):
  1. `trim`. Se a expressão for exatamente o nome de uma variável, devolve o valor da variável COMO ESTÁ, sem reescalar (`:83-90`).
  2. Senão avalia com JEXL. Resultado `Number` vira BigDecimal e passa por `arredondarInterno` (escala 8). Resultado não numérico lança `NumberFormatException("Erro ao avaliar expressão: ...")` (`:106-113`).
- `entry(VariavelExpressao, v)` troca `null` por `ZERO`; então toda variável é não nula nas expressões.
- Variáveis (`VariavelExpressao.java`): baseCalculo, impostoSeletivoCalculado, baseCalculoInformada, impostoSeletivoInformado, aliquotaEfetiva, redutor, ajuste, aliquotaAdRem, aliquotaAdValorem, aliquotaReferencia, aliquotaPadraoOuReferencia, percentualReducao, pRedutorCompraGov, aliquota, quantidade, tributoCalculado, percentualDiferimento, aliquotaAdRemPrincipal, aliquotaAdRemSecundaria, variacaoPontoPercentual, pBio.

[revisado] Semântica do JEXL, verificada executando o serviço Java real (POST `/api/calculadora/regime-geral`, VM do Prumo, 18/12/2026):
- Literal `0.5` (tratamento 17, `baseCalculoInformada*0.5`): com `baseCalculo=333.33` (cClassTrib 222001, cst 222, 2026-03-01) a memória mostra base `R$ 166.66500000` e `vBC` sai `166.66` (166.665 formatado HALF_EVEN em 2 casas). A multiplicação por 0.5 é exata (sem ruído de ponto flutuante binário). Como `toBigDecimal` converte `Number` por `new BigDecimal(n.toString())`, um literal `Double` 0.5 vira `0.5` exato; o port pode tratar o literal como decimal exato.
- Literal `1.00` (tratamentos 20 e 21): cClassTrib 510001 (cst 510, base 200, 2026-03-01) devolve `gDif.pDif="100.00"` (percentual 1.00 em escala 8 vezes 100) e `vDif` igual ao tributo calculado (CBS 1.80, IBSUF 0.20, IBSMun 0.00), `vCBS`/`vIBSUF`/`vIBSMun` = "0.00". O literal `100` é exato.
- `(1-100/100)` (tratamento 40; só cClassTrib 410019, 410020, 410021, cst 410): executa SEM erro (HTTP 200). O resultado numérico NÃO é observável pelo HTTP, porque o cst 410 não tem grupo `gIBSCBS` e o item volta só com `CST` e `cClassTrib` (e `total` com zeros, `vBCIBSCBS` "0.00"). Pela gramática do JEXL (`*` e `/` antes de `-`) e pela divisão customizada, `100/100` = 1 (DECIMAL128, exato) e `1-1` = 0; base 0. Para o port: base de cálculo desse tratamento = 0 sempre. Precedência fora desse caso NÃO foi provada por execução (a confirmar só se surgir expressão nova).
- `MathContext`: o `divide` usa DECIMAL128 (34 dígitos, HALF_EVEN). `add`/`subtract`/`multiply` do JexlArithmetic usam o `MathContext` da aritmética; pelo conhecimento da biblioteca (o jar do JEXL não está no repositório; NÃO provado por execução) o padrão do construtor `JexlArithmetic(boolean)` é DECIMAL128, isto é, só arredondam além de 34 dígitos significativos. Com operandos em escala 8 e magnitude de uma base (até 13 inteiros) os produtos têm no máximo ~30 dígitos, então todo cálculo observável é exato. Divisões do conjunto fechado: `100/100`, `pRedutorCompraGov/100` (redutor hoje é 0, divisão exata), `variacaoPontoPercentual/100` e `pBio/(1-pBio)` (estas duas só na monofasia, inalcançável). O efeito de DECIMAL128 numa divisão inexata (ex.: `pBio/(1-pBio)` = 0.3/0.7) só importa no ramo inalcançável. Não foi possível provar por execução o arredondamento de produtos acima de 34 dígitos (nenhuma entrada válida chega lá); manter 34 dígitos HALF_EVEN nesse caso.
- Resultado inteiro/zero do JEXL (ex.: expressão `0`) vira `BigDecimal` por `new BigDecimal(n.toString())` e passa por `setScale(8)`: o valor é `0E-8` (toPlainString `0.00000000`).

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

Data do fato gerador (`api/model/input/OperacaoInput.java:80-90`, `getFatoGeradorAplicavel`): data de `dhFatoGerador`; senão de `dataHoraEmissao` (deprecado); senão `DataFatoGeradorNaoInformadaException` (REG-021, HTTP 400, por ser `CampoInvalidoException`). [revisado, observado] A exceção só aparece no passo 4 do fluxo (argumento de `tipoDfeService.buscarPorTipo`), portanto DEPOIS de UF (REG-020) e município: com `uf:"ZZ"` e sem data a resposta é 404 `uf-nao-encontrada`; com `uf:"RS"` e sem data é 400 `fato-gerador-nao-informada`, `detail` "A data do fato gerador não foi informada.". Só a PARTE DE DATA é usada: `OffsetDateTime.toLocalDate()` (`OperacaoInput.java:82,84`) mantém a data como escrita no texto, sem converter fuso (`2027-01-01T00:00:00-03:00` dá 2027-01-01).

## 5. Processamento de cada item

Fonte: `domain/service/ProcessamentoItemService.java` (622 linhas). Ordem exata:

1. Defaults que MUTAM o item: `quantidade` nula vira 1; `unidade` nula vira "UN" (`:98-99`).
2. Base de cálculo:
   - Se `gComponentesBC` informado COM ao menos um componente não nulo (`possuiComponentes()` = algum de vProd, vFrete, vSeg, vOutro, vII, vIS, vDesc, vPIS, vCOFINS, vICMS, vICMSUFDest, vFCP, vFCPUFDest, vICMSMono, vISSQN não nulo; `ComponentesBaseCalculoInput.java:88`) [revisado]: `validarBaseCalculoComComponentes` (`:109-117`, `:338-377`).
   - Senão (inclusive `gComponentesBC` presente mas vazio): `validarBaseCalculoLegado` (`:394-425`).
3. `validarNcmNbs` (`:606-620`): NCM e NBS juntos = REG-001; NCM inexistente = REG-002; NBS inexistente = REG-003.
4. `situacaoTributariaService.validarCst(cst, tributo 2, data)` (`:122`): REG-004 se não existir.
5. `validarAliquotasNominais` (`:455-475`), `ANO_LIMITE = 2027`:
   - Ano < 2027 e qualquer alíquota nominal informada (cbs, ibsEstadual, ibsMunicipal, ou `impostoSeletivo.adValorem`/`adRem` dentro de `aliquotasNominais`) [revisado]: REG-036.
   - Ano >= 2027, CST com `inGrupoIbsCbs` e faltando `cbs`, `ibsEstadual` ou `ibsMunicipal`: REG-037.
6. `obterTratamentoClassificacao` (`:145-285`):
   - Busca a classificação CBS/IBS (tributo 2) vigente na data (REG-005 se faltar).
   - `validarClassificacaoTributariaCbsIbs`: o vínculo CST x cClassTrib (REG-006) só é verificado quando `ncm` ou `nbs` vem informado (`:583-598`). Quirk a replicar.
   - `validarVinculoTipoDfe` (REG-029) quando há `tipoDfe`.
   - Busca o tratamento (REG-008 se não achar).
   - Se o tratamento tem `inExigeGrupoDesoneracao`: exige `tributacaoRegular` (REG-009); troca cst e cClassTrib (locais) pelos da `tributacaoRegular`, revalida classificação (`validarClassificacaoTributariaCbsIbs`, vínculo com tipoDfe) e busca de novo o tratamento; [revisado] REG-010 é decidido pelo tratamento da classificação da `tributacaoRegular` (o NOVO, `ProcessamentoItemService.java:~178`), não pelo original que exigiu a desoneração (esse só vai para `tratamentoClassificacaoCbsIbsDesoneracao`); marca `temDesoneracao=true`.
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
- IS presente e BC ausente: `BC = arredondarInterno(BCIS + (II ?? 0))` (`getValorImpostoSeletivoInformado()` = `impostoInformado` ou ZERO, `ImpostoSeletivoInput.java:68`); o resultado é gravado em `item.baseCalculo` (mutação). [revisado]
- II informado e `BC.compareTo(BCIS + II) != 0`: REG-026.
- II ausente e `BC < BCIS`: REG-027.
Comparações por `compareTo` (escala não conta).

### 5.2 Base de cálculo com componentes (`validarBaseCalculoComComponentes`, `:338-377`)

- `tpDoc` deve ser 55 ou 65: `BaseCalculoUnificadaService.java:44-46` lança `CampoInvalidoException` (REG-024, HTTP 400) com a mensagem `Tipo de documento deve ser 55 (NF-e) ou 65 (NFC-e)`. Isso ocorre também com `tpDoc` nulo.
- O ano vem de `getFatoGeradorAplicavel().getYear()` (`ProcessamentoItemService.java:343`).
- Natureza inferida: `ncm` informado = BEM; `nbs` = SERVICO; ambos ou nenhum = nula.
- Com grupo IS: usa `baseIS` calculada pelo `BaseCalculoUnificadaService`; negativa gera REG-023 com `A base de cálculo do Imposto Seletivo calculada a partir dos componentes é negativa`. A BC do IS declarada é comparada com `compareTo(arredondarInterno(calculada))`: diferente gera REG-034; se a declarada for nula, é preenchida com a calculada.
- Sem grupo IS: usa `baseRG` com a mesma lógica sobre `item.baseCalculo`; negativa gera REG-023 com `A base de cálculo calculada a partir dos componentes é negativa` (sem a palavra "Imposto Seletivo"). Base declarada nula é preenchida com a calculada (`ProcessamentoItemService.java:339-377`). [revisado]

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
- `adRem` informado sem unidade: REG-023. [revisado] As alíquotas nominais de IS (`aliquotasNominais.impostoSeletivo`) só são lidas se o item tem o grupo `impostoSeletivo`; sem ele são ignoradas (só um log de debug). A unidade vem de `impostoSeletivo.unidade`.
- NCM com 8 dígitos: adValorem do banco (tributo 1) e adRem do banco (com a unidade do banco).
- NBS com 9 dígitos: só adValorem, por `AliquotaAdValoremServicoService.buscarAliquotaAdValorem(nbs, 1, null, data)`.
- Se adValorem ou adRem não nulo, devolve `AliquotaImpostoSeletivoModel`; senão `null`.
- Consulta de serviço com múltiplas linhas: `ErroGenerico` "Consulta retornou múltiplos valores quando apenas um era esperado." (REG-023). As consultas de produto usam `ORDER BY LENGTH DESC LIMIT 1` (prefixo mais longo do NCM/NBS, descontando exceções).

## 6. Orquestração do cálculo por item

`domain/service/calculotributo/CalculoTributoService.java` (586 linhas):

1. Imposto Seletivo primeiro: `calcularImpostoSeletivo(1, ...)` e depois a memória.
2. CBS, IBS Estadual e IBS Municipal em paralelo (`CompletableFuture`). Falhas são desembrulhadas em `:132-151`. [revisado] Se mais de um falhar, o `CompletableFuture.allOf(cbs, uf, mun).join()` monta a árvore `((CBS, UF), Mun)` e, em cada junção, prefere a exceção do operando da ESQUERDA quando ambos falharam. Logo a exceção que sobe é a do CBS, senão a do IBSUF, senão a do IBSMun, independentemente do tempo de execução (comportamento do JDK, `BiRelay`; não executado aqui, pois não há como forçar dois tributos a falhar de forma distinta pelo HTTP: eles compartilham tratamento e dados). Fixar essa ordem no port. Nota: a memória de cálculo (`gerarMemoriaCalculoCbsIbs`) roda dentro do mesmo future, depois do cálculo daquele tributo, então um erro de memória (ex.: CAL-011) também entra nessa regra.
3. Flags (`:116-119`): `calcularIBSEstadual = calculoIbsHabilitado || nbs não em branco || possuiAliquotaIbsInformada(item, IBS_ESTADUAL)`; idem municipal. `application.ibs.enabled` = true no perfil offline. Um tributo com `calcularTributo=false` devolve `null`.
4. `getIBSCBS` (`:215-228`): se há `gIBSCBSMono`, `gIBSCBS` é `null` (`:221`). `gTransfCred`, `gAjusteCompet`, `gEstornoCred`, `gCredPresOper`, `gCredPresIBSZFM` são sempre `null` (`:520-547`). `gDevTrib` nunca é populado.
5. `getGIBSCBS` (`:231-281`):
   - `pTransferenciaCBS` via `transferenciaService.getPercentualTransferencia(data)` (chamado SEMPRE que existe algum grupo CBS/IBS no item, antes de saber se há compra governamental); ausência lança `RuntimeException("Percentual de transferência de CBS para ente federativo não encontrada.")` (HTTP 500). Se `cbs`, `ibsEstadual` e `ibsMunicipal` são todos `null` (cst sem grupo IBS/CBS, ex.: 410), `getGIBSCBS` devolve `null` ANTES dessa consulta (`CalculoTributoService.java:233-236`) e o item sai só com `CST` e `cClassTrib` [revisado].
   - Consolida a compra governamental BRUTA e calcula a EFETIVA (seção 8).
   - `trataImpactoCompraGov` para CBS, IBSUF e IBSMun (`:284-352`): `gRed` é criado com `pRedAliq=0` se nulo. Com `tributacaoRegular`: `pRedAliq=0`, `pAliqEfet=0`, `tributoDevido=0`; o grupo regular recebe `aliquotaEfetiva` e `tributoDevido` da efetiva. Sem `tributacaoRegular`: `pAliqEfet` e `tributoDevido` vêm da efetiva.
   - `vBC = getVBC(ibsMun, getVBC(ibsEst, getVBC(cbs, null)))`: vale a primeira BC não nula, na prioridade CBS, IBSUF, IBSMun.
   - `vIBS = vIBSUF + vIBSMun` (`:354-358`).
   - `gTribCompraGov` usa a compra governamental BRUTA; se `tributacaoRegular != null` e compraGov não nula, `zerarValores()` (`:268-271`).
   - Se só alguns tributos têm compraGov: `RuntimeException` (`:496-499`).
6. `getTributacaoRegular` (`:417-471`): o primeiro grupo não nulo entre CBS, IBSUF e IBSMun define `CSTReg` e `cClassTribReg`. QUIRK: `getTributacaoRegularIBSUF` devolve `null` quando o IBSUF não tem `tributacaoRegular`, descartando o builder já criado a partir do CBS (`:428-441`). [revisado, resolvido pela leitura do código] A cadeia é `getTributacaoRegularCBS(cbs, null)` -> `...IBSUF(uf, builder)` -> `...IBSMun(mun, builder)`, e CBS/IBSUF/IBSMun devolvem `null` quando o respectivo tributo não tem `tributacaoRegular` (ignorando o `builder` recebido). Resultado: o grupo final só é não nulo se o IBSMun tem `tributacaoRegular`; se o IBSUF não tem, o que veio do CBS se perde e, havendo Mun, o `builder` é recriado só com os campos do Mun. `CSTReg`/`cClassTribReg` vêm do primeiro tributo que criou o builder (CBS, senão UF, senão Mun). Na prática os três tributos compartilham tratamento e `tributacaoRegular`, então o quirk só aparece se algum tributo vier `null` (flags `calcularIBS*` falsos; no perfil offline `application.ibs.enabled=true`, logo não ocorre).
7. `getMonofasia` (`:549-584`): `vTotIBSMonoItem = vIBSMono + vIBSMonoReten - vIBSMonoDif`; idem CBS. O IBS monofásico considera só o IBS Estadual.

## 7. Cálculo de CBS e IBS (`CalculoCbsIbsService.calcularCbsIbs`, `:97-496`)

Constantes: `PBIO=30`, `PDIF=100`, `VARIACAO_EAC=5`, `ALIQUOTA_EAC=0.1922`, `ALIQUOTA_GASOLINA_TIPO_A=0.7925`.

Sequência:
1. Busca tratamento, classificação (vigente na data) e `situacaoTributaria` (item cst, tributo, data). Com `temTributacaoRegular`, cst e cClassTrib vêm da `tributacaoRegular`. Falta: CAL-009 (tratamento), CAL-001 (alíquota). [revisado] CAL-011 não sai de `calcularCbsIbs`: vem da memória de cálculo (`MemoriaCalculoService` chama `FundamentacaoClassificacaoService.buscar`, `CalculoTributoService.java:204-206`). CAL-012 NÃO sai do cálculo: `TributoSituacaoTributariaNaoEncontradoException` só é lançada por `TributoSituacaoTributariaService.consultarPorIdSituacaoTributaria`, chamada apenas em `DadosAbertosService.java:315` (GET `/dados-abertos/fundamentacoes-legais`). No cálculo, `consultarSituacaoTributariaPorCodigo` (`SituacaoTributariaRepository.java:72`) devolve `null` quando não há vínculo cst x tributo vigente; o `null` só explode em `situacaoTributaria.getInGrupoIbsCbs()` (`CalculoCbsIbsService.java:458`), depois de avaliar todas as expressões, com NPE (resulta em CAL-999 / HTTP 500). Na base atual todo cst válido para o tributo 2 existe também nos tributos 3 e 4 (18 situações em cada), logo o caso não é alcançável por HTTP.
   Quando `temTributacaoRegular`, o `cst` e o `cClassTrib` locais vêm da `tributacaoRegular` (só alimentam `obterGrupoDesoneracao`); a `situacaoTributaria` consultada continua sendo a do `item.getCst()` (`:119-125`). `percentualReducao` é buscado pelo `id` da classificação (não pelo código cClassTrib).
2. `if (tratamento.isInPossuiAjuste()) throw new ErroFaltaImplementacaoException(classificacao.codigo())` (`CalculoCbsIbsService.java:135-139`), INCONDICIONAL. O bloco comentado que vem depois (`:141` em diante) é a checagem de `incompativelComSuspensao`, não de monofasia. O tratamento avaliado é o `tratamentoClassificacaoCbsIbs` (`CalculoTributoService.java:113,123,128,204`; busca em `CalculoCbsIbsService.java:111-112`). Em itens com desoneração esse já é o tratamento da classificação da `tributacaoRegular`: `obterTratamentoClassificacao` troca (em variáveis locais; o `item.cst`/`item.cClassTrib` NÃO são alterados [revisado]) cst e cClassTrib e sobrescreve `tratamentoClassificacaoCbsIbs` (`ProcessamentoItemService.java:166-181`); o tratamento original da classificação que exige desoneração fica em `tratamentoClassificacaoCbsIbsDesoneracao` e só alimenta a memória de cálculo (`CalculoTributoService.java:82-90,203`). Efeito: cClassTrib que não exige desoneração responde CAL-007 / NAO_IMPLEMENTADO quando o seu tratamento vigente tem `TRTR_IN_POSSUI_AJUSTE=1`; cClassTrib que exige desoneração (tratamentos 22, 38, 39, 41; ex.: 550001, 550023) responde CAL-007 só se o tratamento da classificação informada em `tributacaoRegular` tem ajuste=1. No banco gerado pelas migrações V0002-V0059, juntando `TRATAMENTO_CLASSIFICACAO`, `CLASSIFICACAO_TRIBUTARIA` e `TRATAMENTO_TRIBUTARIO` pelas vigências, em 2026-06-01 e em 2027-01-01 os cClassTrib sem desoneração e com ajuste são 620001-620007, 800001, 800002, 810001, 811001-811003, 830001, 221002, 221003 e 221004. 550023 usa o tratamento 41 (ajuste=1) mas exige desoneração, então não entra nessa lista. 220001-220003 e 221001 não entram (221001 usa o tratamento 43, sem ajuste). Confirmado por `ObservabilidadeControllerTest.java:46`: o item 2 de `entrada.json` (cst 620, cClassTrib 620001) dá `NAO_IMPLEMENTADO`. Recalcular a lista no banco real, não neste inventário. Como todo tratamento de monofasia (23-28, 41) também tem ajuste=1, o `grupoMonofasia` (seção 7.2) é inalcançável, exceto no tratamento 41 quando usado como tratamento original de desoneração (caso em que não é avaliado no cálculo). O ramo "Uniforme setorial com `inPossuiMonofasia`" (`:208-280`) existe no código.
3. `percentualReducao`: se `inPossuiPercentualReducao`, `dividirPorCem(percentualReducaoService.buscar(classificacao.id(), tributo, data))` ([revisado] o primeiro argumento é o ID da classificação, `CalculoCbsIbsService.java:190-194`, não o código); ausência = CAL-010. No banco todos os 43 tratamentos têm esse flag = 1.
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
   e. Diferimento SÓ se `expressaoPercentualDiferimento` E `expressaoValorDiferimento` não estão em branco (`isNoneBlank`, `:405-456`). Calcula `vDif`; depois `tributoCalculado = arredondar(tributoCalculado - vDif)` e `tributoDevido = arredondar(tributoCalculado[já subtraído] - vDif)`, ou seja, subtrai `vDif` duas vezes (`:445-446`). Ambos com piso 0. Replicar literalmente. Hoje, no banco, a expressão de diferimento usa `tributoCalculado*1.00` (tratamentos 20 e 21), então `vDif = tributoCalculado` e o resultado final é 0 (piso). [revisado] Observado em 510001 (2026-03-01, base 200): `gDif.pDif="100.00"`, `gDif.vDif` = 1.80 (CBS) / 0.20 (IBSUF) / 0.00 (IBSMun) e `vCBS`/`vIBSUF`/`vIBSMun` = "0.00". Como `pDif` = 100%, a subtração dupla não é distinguível por HTTP (piso 0 cobre os dois casos); `vDif` NÃO é reescrito pela subtração, fica o valor avaliado. Conjuntos de variáveis: a expressão de percentual de diferimento (`variaveis5`) e a de valor (`variaveis6`) recebem apenas tributoCalculado, quantidade, baseCalculo, aliquota, aliquotaEfetiva, baseCalculoInformada, impostoSeletivoInformado/Calculado, percentualReducao, aliquotaPadraoOuReferencia, aliquotaReferencia, aliquotaAdValorem, aliquotaAdRem, ajuste e redutor (mais `percentualDiferimento` na de valor); NÃO recebem as variáveis de monofasia nem `pRedutorCompraGov`. Em modo estrito do JEXL uma variável ausente do mapa é erro. Todas as demais variáveis ausentes são mapeadas para ZERO por `entry`. A variável `aliquota` nas expressões de efetiva, base, calculado e devido é `resultadoAliquota` (pós-expressão de alíquota), não o valor bruto.
8. Se `!situacaoTributaria.inGrupoIbsCbs` o resultado é `null` (`:458`).
9. Montagem do retorno (`:474-495`):
   - `grupoReducao` é `null` se `!inGrupoReducao` ou (`temTributacaoRegular && tpEnteGov == null`); senão `obterGrupoReducao` (null se `percentualReducao` ou `aliquotaEfetiva` nulos; `pRedAliq = pRed.movePointRight(2)`; `pAliqEfet = aliquotaDividida ? efetiva.movePointRight(2) : efetiva`).
   - `compraGovernamental` só quando `tpEnteGov != null` (`pAliq = efetiva.movePointRight(2)` SEMPRE, mesmo quando a alíquota não foi dividida por 100; `vTrib = resultadoTributoDevido` local, NÃO o valor zerado por `temTributacaoRegular`; `CalculoCbsIbsService.java:477,498-524`). Alíquota efetiva nula nesse ponto gera NPE. [revisado]
   - `tributacaoRegular` via `obterGrupoDesoneracao`: `aliquotaEfetiva = aliquota * (1 - pRed)` quando `possuiPercentualReducao`; `tributoDevido = multiplicar(base, efetiva)` (calculado com a efetiva ANTES do `movePointRight`); `aliquotaEfetiva` em `movePointRight(2)` se dividida por 100; o grupo também carrega `cst`, `cClassTrib` e `baseCalculo` (a base já avaliada) [revisado]. `aliquota` aqui é `resultadoAliquota` (pode ser nula e gerar NPE no ramo "Alíquotas Combinadas"); `percentualReducao` nulo vira ZERO.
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
- [revisado, executado no Java real em 2029-03-01, base 1000, `aliquotasNominais` cbs 1, ibsEstadual 2, ibsMunicipal 3, cst 000 cClassTrib 000001; `pTransferenciaCBS` = 10]: União (1): `gCBS.vCBS`=60.00 (`pAliqEfet`=6.00), UF e Mun 0.00, `vIBS`=0.00; Estado (2): `vCBS`=9.00 (`pAliqEfet`=0.90), `vIBSUF`=51.00 (`pAliqEfet`=5.10), `vIBSMun`=0.00, `vIBS`=51.00; Município (4): idem Estado, com 51.00 em `vIBSMun`; nos três casos `gTribCompraGov` bruto (CBS 1.00/10.00, UF 2.00/20.00, Mun 3.00/30.00), `gRed.pRedAliq`="0.00" e `oper.gCompraGov` = `{tpEnteGov, pRedutor:"0.00", tpOperGov}`; `total` usa os valores efetivos. Isso confirma as fórmulas acima.
- Goldens: `src/test/resources/entradas/calculoscorretos/compras-governamentais/testes/cenario_0X_*_{input,output_regime_geral}.json` (6 cenários).

## 9. Imposto Seletivo e aviso de dados simulados

### 9.1 Imposto Seletivo (`CalculoImpostoSeletivoService.java`, 218 linhas)

- Só as expressões de base de cálculo, tributo calculado e tributo devido são avaliadas. Os blocos de alíquota e alíquota efetiva estão comentados, então `aliquota` e `aliquotaEfetiva` valem 0 no contexto. `impostoSeletivoCalculado` = ZERO. [revisado] Variáveis do IS: `quantidade` = `impostoSeletivo.quantidade` (NÃO a do item; nula vira 0 por `entry`), `baseCalculoInformada` = `impostoSeletivo.baseCalculo`, `impostoSeletivoInformado` = `impostoInformado` ou 0 (`CalculoImpostoSeletivoService.java:75-82`). No lado CBS/IBS, a base é `item.baseCalculo - impostoSeletivoInformado + impostoSeletivoCalculado`, onde `impostoSeletivoCalculado` é o `vIS` calculado (ZERO se não há IS) e `impostoSeletivoInformado` é 0 sem grupo IS (`CalculoCbsIbsService.java:154-163`).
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
[revisado] Todos os passos, números de linha e valores do enum conferidos contra o Java; a data usada é `operacao.getFatoGeradorAplicavel()` (`dhFatoGerador`, senão `dataHoraEmissao`; ambos `.toLocalDate()` SEM converter fuso; nenhum dos dois: `DataFatoGeradorNaoInformadaException`). O CST comparado é a string crua do item (`"010"`, `"220"`, `"221"`). Confirmado por execução: 2027-01-01 gerou `6`; 2026-01-01 com CST 010 gerou `5` (mesmo com cClassTrib 000001 e sem NCM); 2026-01-01 com CST 000 não gerou cabeçalho.
Linhas em `AvisoDadosSimuladosService.java`: passo 1 `:27-29`; passo 3 `:49-50`; passo 4 `:53-54`; passo 5 `:57-69`. Na prática: data em 2027 ou depois dá sempre 6 (passo 1); data até 2026 dá 5 (CST 010/220/221 e data depois de 2025-12-31) ou ausência de cabeçalho (passo 4, caso comum). Só o passo 5 (retornos 1, 2, 3 e 4) é código morto, pois exige data de 2027 ou depois e o passo 1 já retornou.

## 10. Memória de cálculo

`domain/service/MemoriaCalculoService.java` (133 linhas) e `token/*`. Só é gerada se `application.memoriacalculo.enabled` (true no perfil offline).
- Modelo: texto da `CLTR_MEMORIA_CALCULO` da classificação, com placeholders `[chave]`; chave desconhecida vira vazio; colchete sem fechamento deixa o texto como está; texto vazio vira `Texto de memória de cálculo não encontrado`.
- Chaves CBS/IBS (`MemoriaCalculoService.java:86-99`; `quantidade` = `toString()` ou "0" se nula, `:92`): norma (`FDLG_TEXTO_CURTO`), tratamento (descrição), base_calculo, aliquota_ad_valorem, aliquota_ad_rem, quantidade, unidade, percentual_reducao, percentual_diferimento, valor_diferimento, aliquota_desoneracao ("0"), montante_desoneracao ("0").
- Chaves IS (`MemoriaCalculoService.java:120-127`; `quantidade` = `Objects.toString(quantidade, "")`, `:126`, vazio se nula): norma, tratamento, base_calculo, aliquota_ad_valorem, aliquota_ad_rem, quantidade, unidade.
- Todos os números com `BigDecimal.toString()` (ver seção 2).

## 11. Totais (`ValoresTotaisDomain.create`, `api/model/roc/ValoresTotaisDomain.java:26`, `api/model/roc/*` e `roc/reduce`)

- [revisado] Não há filtro de "item calculado": cada total filtra por presença do grupo (`possuiBaseCalculoIBSCBS`, `possuiIBSUF`, `possuiIBSMun`, `possuiCbs`, `possuiMonofasia` etc.), ou seja, itens sem `gIBSCBS` (ex.: cst 410) contribuem 0. `IBSCBSTot` só é `null` se a lista de itens for vazia, o que `@NotEmpty` impede; com itens sem grupo o `total` existe com tudo zerado (observado: `vBCIBSCBS` "0.00", `gIBSUF`, `gIBSMun`, `gCBS`, `gMono` zerados). `ISTot` só existe se algum item tem IS (`possuiImpostoSeletivo`). `gEstornoCred` só existe se algum item tem estorno (nunca hoje). `vBCIBSCBS` soma `gIBSCBS.vBC` por item, `gIBS.vIBS` = `vIBSUF` total + `vIBSMun` total (somas sem arredondar; um item com UF 1.23456 e Mun 0.61728 dá `vIBS` total 1.85). Ordem dos itens: `sorted()` por `nObj` com nulos primeiro (`ObjetoDomain.java:151`).
- Somas sem arredondar (escala 8), formatadas só na serialização.
- `gIBSUF`, `gIBSMun`, `gCBS` e `gMono` sempre existem nos totais, zerados quando não há dado.
- Estrutura na seção 12.

## 12. Formatos JSON

### 12.1 Entrada (campos em ordem de declaração; só campos, sem getters: `@JsonAutoDetect(fieldVisibility=ANY)`)

`OperacaoInput` (`api/model/input/OperacaoInput.java:34-74`): `id` (obrigatório), `versao` (obrigatório), `dhFatoGerador`, `dataHoraEmissao` (deprecado), `municipio` (obrigatório, Long, 0..9999999), `uf` (tamanho exato 2), `tpDoc` (Integer, 1..999), `gCompraGov`, `itens` (obrigatório, não vazio).

`ItemOperacaoInput`: `numero` (obrigatório, 1..9999999), `ncm`, `nbs`, `cst` (obrigatório, `\d+`, tamanho 3), `cClassTrib` (obrigatório, `\d+`, tamanho 6), `baseCalculo` (>= 0, até 13 inteiros e 2 decimais), `quantidade` (até 11 inteiros e 4 decimais), `unidade`, `impostoSeletivo`, `tributacaoRegular`, `gComponentesBC`, `aliquotasNominais`.

`ImpostoSeletivoInput`: `cst` (obrigatório, `\d+`, tamanho 3), `cClassTrib` (obrigatório, `\d+`, tamanho 6), `baseCalculo` (obrigatório, >= 0, 13,2), `quantidade` (>= 0, 11,4), `unidade`, `impostoInformado` (>= 0, 13,2; ausente vale ZERO). [revisado: o doc original omitia os obrigatórios `cst`/`cClassTrib` e o `>= 0` de quantidade/impostoInformado]

`TributacaoRegularInput`: `cst` (obrigatório, `\d+`, tamanho 3), `cClassTrib` (obrigatório, `\d+`, tamanho 6). [revisado: obrigatórios]

`AliquotasNominaisInput`: `cbs`, `ibsEstadual`, `ibsMunicipal` (>= 0, 3 inteiros e 4 decimais, máx 100.00 inclusivo); `impostoSeletivo {adValorem (>= 0, 3,4, máx 100.00), adRem (>= 0.00, sem Digits)}`.

[revisado] `CompraGovernamentalInput` (`gCompraGov`, `@Valid`): `tpEnteGov` (obrigatório; inteiro 1 União, 2 Estado, 3 Distrito Federal, 4 Município, 5 Consórcio Público, 6 Comitê Gestor do IBS; serialização via `@JsonValue` = número), `tpOperGov` (opcional; inteiro 1..5: 1 Fornecimento com pagamento posterior, 2 Recebimento do pagamento com fornecimento já realizado, 3 Fornecimento com pagamento já realizado, 4 Recebimento do pagamento com fornecimento posterior, 5 Fornecimento e recebimento do pagamento concomitantes). Valor fora do enum: HTTP 400 com detail `JSON parse error: Cannot deserialize value of type `br.gov.serpro.rtc.api.model.input.calculadora.enumeration.TipoEnteGovernamental` from String "9": not one of the values accepted for Enum class: [1, 2, 3, 4, 5, 6]` (capturado). `gCompraGov` sem `tpEnteGov`: 400 `[gCompraGov.tpEnteGov: must not be null]` (capturado).

[revisado] Convenções de campo: a visibilidade é por CAMPO (`@JsonAutoDetect(fieldVisibility=ANY, getter/setter NONE)` em `api/model/SerializationVisibility.java`), logo os nomes JSON são exatamente os nomes dos campos Java (`cClassTrib`, `gComponentesBC`, `vICMSUFDest`). Número JSON aceita inteiro, decimal e notação científica; `"2026"` string e `2026.5` também são coagidos pelo Jackson (capturado na NFS-e: `"anoFatoGerador":"2026"` virou 2026; `2026.5` virou 2026).

`ComponentesBaseCalculoInput` (todos >= 0, sem limite de dígitos): vProd, vFrete, vSeg, vOutro, vII, vIS, vDesc, vPIS, vCOFINS, vICMS, vICMSUFDest, vFCP, vFCPUFDest, vICMSMono, vISSQN.

Datas: `LocalDate` por regex `\d{4}-\d{2}-\d{2}`; `OffsetDateTime` por regex `\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}([+-]\d{2}:\d{2}|Z)`. Erro de formato: `Campo '%s' [%s] inválido. Formato esperado: '%s'. Exemplo de valor: '%s'`.

[revisado] Os deserializadores de data são registrados globalmente (`config/JacksonConfig.java:21-25`, `deserializerByType`), logo valem também para `dhFatoGerador`/`dataHoraEmissao`. Para `OffsetDateTime` o formato esperado impresso é `yyyy-MM-dd'T'HH:mm:ssXXX` e o exemplo `2026-01-05T13:45:00-03:00 ou 2026-05-22T10:57:23Z`; para `LocalDate`, `yyyy-MM-dd` e `2026-01-05`. `%s` do primeiro campo é o nome do campo JSON corrente (`p.currentName()`). Passou na regex mas falhou ao interpretar (ex.: mês 13): mesma mensagem. Atenção: a data/hora é `parse(value, ISO_OFFSET_DATE_TIME)` e depois `.toLocalDate()` (data LOCAL do offset informado, sem converter para UTC). Capturado: `{"dhFatoGerador":"2026-01-01"}` gera HTTP 400, `detail` = `JSON parse error: Campo 'dhFatoGerador' [2026-01-01] inválido. Formato esperado: 'yyyy-MM-dd'T'HH:mm:ssXXX'. Exemplo de valor: '2026-01-05T13:45:00-03:00 ou 2026-05-22T10:57:23Z'`.

[revisado] Mensagens do Bean Validation (resolvido por execução): o locale do servidor entrega as mensagens PADRÃO DO HIBERNATE VALIDATOR EM INGLÊS, exceto as mensagens explícitas do código. Capturadas: `must not be null`, `must not be empty`, `size must be between 3 and 3`, `size must be between 2 and 2`, `must be greater than or equal to 1`, `must be greater than or equal to 0` (`@Min(0)`/`@PositiveOrZero`), `must be less than or equal to 999`, `must be greater than 0` (`@Positive`), `numeric value out of bounds (<13 digits>.<2 digits> expected)` (`@Digits`; com 11 e 4 para quantidade, 3 e 4 para alíquotas), `must be less than or equal to 100.00` (`@DecimalMax("100.00")`), `must be greater than or equal to 0.00` (`@DecimalMin("0.00")`), e a explícita `Informar somente dígitos` (`@Pattern`, em português). O handler monta `Um ou mais campos são inválidos - ` + `[campo: mensagem] ` para cada erro (cada item termina em espaço, inclusive o último) (`api/exceptionhandler/ApiExceptionHandler.java:82-98`). O nome do campo é o caminho do Bean Validation (`itens[0].cst`, `gCompraGov.tpEnteGov`, `itens[0].aliquotasNominais.impostoSeletivo.adRem`). [revisado] A ORDEM das violações NÃO é determinística: o mesmo corpo de entrada gerou ordens diferentes em duas chamadas (o Hibernate Validator itera um `Set` por hash). O port não consegue (nem precisa) reproduzir essa ordem; testes devem comparar o conjunto de `[campo: mensagem]`.

### 12.2 Saída (`@JsonInclude(NON_NULL)`, ordem por `@JsonPropertyOrder`)

Todos os números saem como STRING, formatados pelos serializers de `config/serializer`: `TDec1302` (moeda, escala 2), `TDec0302_04` (alíquota, seção 2), `TDec1104OpRTC` (quantidade), `StringTCST` (`\d{3}`), `StringTcClassTrib` (`\d{6}`), `StringUTrib` (1 a 6 caracteres). Valor negativo lança `IllegalArgumentException` (HTTP 500 presumido; a confirmar: não há entrada que produza valor negativo na saída). Mensagens exatas [revisado]: `Números negativos não são permitidos para TDec1302` (moeda), `... para TDec_0302_04` (alíquota), `... para TDec_1104OpRTC` (quantidade). A checagem é `value.signum() < 0` sobre o valor BRUTO (escala 8), antes do arredondamento: `-0.001` já falha. `StringTCST`: `IOException("TCST deve ser uma string de exatamente 3 dígitos numéricos")`; `StringTcClassTrib`: `IOException("TcClassTrib deve ser uma string de exatamente 6 dígitos numéricos")`; `StringUTrib` (vazio ou > 6): `IOException("uTrib deve ter entre 1 e 6 caracteres")`. `null` em campo com serializer escreve `null`, mas `NON_NULL` já o omite antes. [revisado] A saída real é JSON COMPACTO (sem espaços, sem quebra de linha); o pretty-print com " : " existe só nos goldens (formato do arquivo, não da API). `Content-Type: application/json` (sucesso). Capturado (1 item, 2026-01-01, NCM 24021000, CST 000/000001, base 200): `{"objetos":[{"nObj":1,"tribCalc":{"IBSCBS":{"CST":"000","cClassTrib":"000001","gIBSCBS":{"vBC":"200.00","gIBSUF":{"pIBSUF":"0.10","vIBSUF":"0.20","memoriaCalculo":"..."},"gIBSMun":{"pIBSMun":"0.00","vIBSMun":"0.00","memoriaCalculo":"..."},"vIBS":"0.20","gCBS":{"pCBS":"0.90","vCBS":"1.80","memoriaCalculo":"..."}}}},"calculoSimulado":false}],"total":{"tribCalc":{"IBSCBSTot":{"vBCIBSCBS":"200.00","gIBS":{"gIBSUF":{"vDif":"0.00","vDevTrib":"0.00","vIBSUF":"0.20"},"gIBSMun":{"vDif":"0.00","vDevTrib":"0.00","vIBSMun":"0.00"},"vIBS":"0.20","vCredPres":"0.00","vCredPresCondSus":"0.00"},"gCBS":{"vDif":"0.00","vDevTrib":"0.00","vCBS":"1.80","vCredPres":"0.00","vCredPresCondSus":"0.00"},"gMono":{"vIBSMono":"0.00","vCBSMono":"0.00","vIBSMonoReten":"0.00","vCBSMonoReten":"0.00","vIBSMonoRet":"0.00","vCBSMonoRet":"0.00"}}}}}` (sem `oper`, `gRed`, `gDif`: nulos omitidos; com `gCompraGov` aparecem `"oper":{"gCompraGov":{"tpEnteGov":2,"pRedutor":"0.00","tpOperGov":1}}` e `gRed:{"pRedAliq":"0.00","pAliqEfet":"0.10"}` dentro de gIBSUF/gIBSMun).

- `ROCDomain`: `oper`, `objetos`, `total`.
- `OperacaoConsumoDomain`: `gCompraGov`. [revisado] `CompraGovernamentalDomain` (`api/model/roc/CompraGovernamentalDomain.java:26`): `tpEnteGov` (INTEIRO, `@JsonValue`), `pRedutor` (TDec0302_04, padrão ZERO, logo `"0.00"`), `tpOperGov` (inteiro; omitido se nulo).
- [revisado] Grupos que o doc original citava sem estrutura: `TransferenciaCreditoDomain` (`gTransfCred`): `vIBS`, `vCBS` (moeda, padrão ZERO). `AjusteCompetenciaDomain` (`gAjusteCompet`): `competApur` (String), `vIBS`, `vCBS` (moeda, sem padrão). `CreditoPresumidoOperacaoDomain` (`gCredPresOper`): `vBCCredPres` (moeda), `cCredPres` (Integer), `gIBSCredPres`, `gCBSCredPres` (ambos `IBSCBSCreditoPresumidoDomain`: `pCredPres` (TDec0302_04), `vCredPres`, `vCredPresCondSus` (moeda)). `CreditoPresumidoIBSZFMDomain` (`gCredPresIBSZFM`): `competApur` (String), `tpCredPresIBSZFM` (Integer), `vCredPresIBSZFM` (moeda, padrão ZERO). `indDoacao` é Integer cru (sem serializer). `EstornoCreditoDomain`: `vIBSEstCred`, `vCBSEstCred` (moeda, sem padrão). Em `ObservabilidadeItemDomain`: `nObj`, `estadoItem` (enum como texto, ex. `"INCONSISTENCIA_ENTRADA"`), `tribCalc`, `erros`.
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

Corpo `ProblemDetail` [revisado, confirmado por execução]: `Content-Type: application/problem+json`; campos NESTA ORDEM: `type`, `title`, `status`, `detail`, `instance`, `timestamp` (e, só na observabilidade, `errors` depois de `timestamp`). `instance` EXISTE: é o caminho da requisição COM o context-path (`/api/calculadora/regime-geral`, `/api/calculadora/nfse/base-calculo`), injetado pelo Spring. `timestamp` é `Instant.now()` serializado em ISO-8601 com 9 casas de fração e `Z` (ex.: `2026-12-18T16:50:40.142802713Z`; as casas variam, nano ou micro conforme o relógio; não comparar byte a byte). `type` = `{scheme}://{host}/errors/{slug}` (`HttpUtils.getBaseURL`: scheme e host da requisição, SEM porta e SEM context-path; `ServletUriComponentsBuilder.fromCurrentRequestUri`). Na rede interna capturada: `http://rtc-regular/errors/ncm-nao-encontrada`. `detail` é omitido quando a mensagem da exceção é nula (ex.: NPE de `Map.of` com `null`, ver 16).

Capturados (corpos reais, chaves na ordem do fio):
- 422 `{"type":"http://rtc-regular/errors/ncm-nbs-simultaneas","title":"NCM e NBS informadas simultaneamente","status":422,"detail":"Não é permitido informar NCM e NBS simultaneamente para um item","instance":"/api/calculadora/regime-geral","timestamp":"2026-12-18T16:51:24.430278760Z"}`
- 422 `{"type":"http://rtc-regular/errors/aliquotas-nominais-nao-informadas","title":"Alíquotas nominais não informadas","status":422,"detail":"As alíquotas nominais (os três campos cbs, ibsEstadual e ibsMunicipal) devem ser informadas para operações com fato gerador a partir de 01/01/2027","instance":"/api/calculadora/regime-geral","timestamp":"2026-12-18T16:50:40.142802713Z"}`
- 404 `{"type":"http://rtc-regular/errors/ncm-nao-encontrada","title":"NCM não encontrada","status":404,"detail":"NCM de código 99999999 não encontrada para a data 2026-01-01","instance":"/api/calculadora/regime-geral","timestamp":"2026-12-18T16:51:08.925579166Z"}`
- 400 (REG-021) `{"type":"http://rtc-regular/errors/fato-gerador-nao-informada","title":"Data do fato gerador não informada","status":400,"detail":"A data do fato gerador não foi informada.","instance":"/api/calculadora/regime-geral","timestamp":"2026-12-18T16:51:06.428535534Z"}`
- 400 (bean validation) `{"type":"http://rtc-regular/errors/erro-de-sistema-nao-previsto","title":"Campos inválidos.","status":400,"detail":"Um ou mais campos são inválidos - [id: must not be null] [versao: must not be null] [itens: must not be empty] [municipio: must not be null] ","instance":"/api/calculadora/regime-geral","timestamp":"2026-12-18T16:52:17.815906287Z"}` (entrada `{}`; atenção ao `type`: é o slug de ERRO_SISTEMA, não um slug próprio, porque `createProblem` chama `ProblemType.from(MethodArgumentNotValidException)` e o título é sobrescrito depois)
- 400 (JSON inválido) `{"type":"http://rtc-regular/errors/erro-de-sistema-nao-previsto","title":"Erro de sistema não previsto","status":400,"detail":"JSON parse error: Unexpected end-of-input within/between Object entries","instance":"/api/calculadora/regime-geral","timestamp":"2026-12-18T16:52:...Z"}`
- 400 (tipo errado) detail `JSON parse error: Cannot deserialize value of type `java.lang.Long` from String "abc": not a valid `java.lang.Long` value`
- 400 (corpo vazio ou `null`) detail `Required request body is missing: public org.springframework.http.ResponseEntity<br.gov.serpro.rtc.api.model.roc.ROCDomain> br.gov.serpro.rtc.api.controller.CalculadoraTributoController.calcularTributos(br.gov.serpro.rtc.api.model.input.OperacaoInput)` (a mensagem do Spring carrega a assinatura do método; o port decide se a replica).
- Erros do próprio Spring (sem passar por `createProblem`; SEM `timestamp`, `type` = `about:blank`, `title` = frase HTTP em inglês): 405 `{"type":"about:blank","title":"Method Not Allowed","status":405,"detail":"Method 'GET' is not supported.","instance":"/api/calculadora/regime-geral"}` (cabeçalho `Allow: POST`); 415 `{"type":"about:blank","title":"Unsupported Media Type","status":415,"detail":"Content-Type 'text/plain' is not supported.","instance":"/api/calculadora/regime-geral"}` (cabeçalho `Accept: application/json`); 404 de rota inexistente `{"type":"about:blank","title":"Not Found","status":404,"detail":"No static resource calculadora/nao-existe.","instance":"/api/calculadora/nao-existe"}`.

[revisado] O doc original omitia o status por exceção das classes de domínio, que é decisivo. Hierarquia (`domain/service/exception/*`): `EntidadeNaoEncontradaException` (abstrata, extends RuntimeException) é pai de AliquotaAdRemNaoEncontrada, AliquotaNaoEncontrada, AliquotaPadraoNaoEncontrada, AliquotaReferenciaNaoEncontrada, ClassificacaoTributariaNaoEncontrada, FundamentacaoClassificacaoNaoEncontrada, IndicadorOperacaoNaoEncontrado, MunicipioNaoEncontrado, NbsNaoEncontrada, NcmNaoEncontrada, PercentualReducaoNaoEncontrado, SituacaoTributariaNaoEncontrada, TratamentoClassificacaoNaoEncontrado, TratamentoTributarioNaoEncontrado, TributoSituacaoTributariaNaoEncontrado, UfNaoEncontrada: TODAS dão HTTP 404. A tabela por código está em 13.2.2.

| Exceção capturada pelo handler | HTTP |
|---|---|
| `ValidacaoException` e subclasses (todas as demais com código REG/CAL, ver 13.2.2) | 422 (`:101`) |
| `EntidadeNaoEncontradaException` e subclasses (16 classes acima) | 404 (`:126`) |
| `CampoInvalidoException` (extends `NegocioException`; subclasse `DataFatoGeradorNaoInformadaException` = REG-021) | 400 (`:119`) |
| `EstruturaInconsistenteException` (abstrata; nenhuma subclasse encontrada no código) | 400 |
| `CaptchaException` (extends `ValidacaoException`, mas o handler mais específico vence) | 400 |
| `PlataformaDownloadNaoEncontradaException` (extends RuntimeException) | 404 (`:134`) |
| `MethodArgumentNotValid` | 400; title `Campos inválidos.`; type = slug de ERRO_SISTEMA (capturado) |
| `HttpMessageNotReadable` | 400; detail = `getLocalizedMessage()`; title `Erro de sistema não previsto` (porque `ERRO_LEITURA_MENSAGEM` não existe no enum, `:64-71`); detail sempre começa com `JSON parse error: ` para erro de parse/tipo/enum/data (capturado) |
| `MethodArgumentTypeMismatchException` | 400; detail `Parâmetro inválido [%s: %s] ` (propriedade, valor; com espaço final), title `Tipo de argumento inválido` (`:73-79`) |
| `ErroInternoSistemaException` | 500; [revisado] title `Erro interno do sistema`, type slug `erro-interno-de-sistema` (a classe É o `ProblemType.ERRO_INTERNO_SISTEMA`; o doc original dizia "Erro de sistema não previsto"). Subclasse `FormaAplicacaoNaoDefinidaException` casa com title `Forma de Aplicação de Percentual não definida`, slug `forma-aplicacao-percentual-nao-definida`; `FormaAplicacaoNaoTratadaException` (também filha de ErroInterno) NÃO está no enum e cai em `Erro de sistema não previsto` |
| `Exception` genérica (inclui NPE, `IllegalArgumentException`, `IllegalStateException`) | 500; title `Erro de sistema não previsto`, type slug `erro-de-sistema-nao-previsto`; `detail` = `ex.getMessage()` (omitido se nulo). Capturado: NPE por `"pis":null` na NFS-e gera `{"type":"http://rtc-regular/errors/erro-de-sistema-nao-previsto","title":"Erro de sistema não previsto","status":500,"instance":"/api/calculadora/nfse/base-calculo","timestamp":"..."}` |

Exceções não mapeadas por `ProblemType.from` (casa por classe EXATA) usam o título de ERRO_SISTEMA mesmo com o status certo: ex. `IndicadorOperacaoNaoEncontradoException` (404, title `Erro de sistema não previsto`) e `SiglaDFeNaoEncontradaException` (está no enum: `Sigla DFe não reconhecida`, 422).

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
| REG-006 | `ProblemType.java:112` [revisado: era `:104-107`, citação trocada] | ClassificacaoTributariaNaoVinculadaSituacaoTributaria | Classificação tributária não vinculada à situação tributária | classificacao-tributaria-nao-vinculada-situacao-tributaria | cClassTrib | INCONSISTENCIA_ENTRADA | A classificação tributária informada não está vinculada à situação tributária selecionada. |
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

[revisado] Conferência mecânica: as 49 linhas REG/CAL da tabela acima (exceção, title, slug, campo padrão, estado e detail) foram comparadas por script com o enum `ProblemType.java` e batem, EXCETO a citação de linha de REG-006 (corrigida). A coluna "Linha" é a linha onde a constante do enum começa (`NOME(`), não a do `new CodigoErro`, que fica 2 linhas abaixo (3 nas constantes com título em duas linhas: REG-027 e REG-029). REG-026 e REG-034 têm o mesmo slug `base-calculo-inconsistente` e o mesmo title `Base de cálculo inconsistente`; a diferença é só o `detail` do catálogo e a classe. O `estado` é `INCONSISTENCIA_ENTRADA` para todos os REG, `FALHA_TECNICA` para CAL exceto CAL-007 (`NAO_IMPLEMENTADO`). Campo padrão "-" na tabela = `null` no Java (pointer sem sufixo).

### 13.2.2 Status HTTP por código [revisado: seção nova; derivada da hierarquia de classes e confirmada por execução onde marcado]

- 404 (`EntidadeNaoEncontradaException`): REG-002 (capturado), REG-003, REG-004, REG-005 (capturado), REG-008, REG-019 (capturado), REG-020 (capturado), CAL-001, CAL-002, CAL-003, CAL-004, CAL-009, CAL-010, CAL-011, CAL-012 (CAL-012 só é construída no GET `/dados-abertos/fundamentacoes-legais`, nunca no cálculo, e o `String.format` com `s%` provavelmente lança `IllegalFormatException` antes, o que daria 500 genérico; ver 13.4 e seção 18 item 12).
- 400 (`CampoInvalidoException`): REG-024, REG-021 (capturado).
- 500: CAL-999 (`ErroInternoSistemaException`).
- 422 (`ValidacaoException`): REG-001 (capturado), REG-006, REG-007, REG-009 (capturado), REG-010, REG-011 (capturado), REG-012, REG-013 (capturado), REG-014, REG-015, REG-016, REG-018, REG-022, REG-023, REG-025, REG-026 (capturado), REG-027, REG-028, REG-029, REG-030, REG-031, REG-032, REG-033, REG-034, REG-035, REG-036, REG-037 (capturado), CAL-005, CAL-006, CAL-007, CAL-008.
- No endpoint de observabilidade o status HTTP do item é sempre 200 (o erro vai em `erros`); só falhas globais viram 422 com `ErrosCalculoException` (seção 14).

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

[revisado] Tabela completa (texto exato de `CodigoValidacao.java:18-65`; a busca é pelo NOME SIMPLES da anotação do Bean Validation via `codeFrom`, e qualquer outro nome cai em `VAL-000`; `fromCodigo` serve o `GET /observabilidade/erros?codigo=VAL-xxx`, capturado para VAL-001 e REG-001):

| Código | Anotação | title | descricao |
|---|---|---|---|
| VAL-001 | NotNull | Campo obrigatório não informado | O campo marcado como obrigatório não foi preenchido na requisição. |
| VAL-002 | NotBlank | Campo obrigatório em branco | O campo não pode estar em branco ou conter apenas espaços. |
| VAL-003 | NotEmpty | Lista ou campo não pode estar vazio | O campo ou lista informado não pode estar vazio. |
| VAL-004 | Size | Tamanho fora do intervalo permitido | O valor informado não atende aos limites de tamanho mínimo e/ou máximo definidos. |
| VAL-005 | Min | Valor abaixo do mínimo permitido | O valor informado é inferior ao mínimo aceito para o campo. |
| VAL-006 | Max | Valor acima do máximo permitido | O valor informado é superior ao máximo aceito para o campo. |
| VAL-007 | DecimalMin | Valor decimal abaixo do mínimo permitido | O valor decimal informado é inferior ao mínimo aceito para o campo. |
| VAL-008 | DecimalMax | Valor decimal acima do máximo permitido | O valor decimal informado é superior ao máximo aceito para o campo. |
| VAL-009 | Pattern | Formato inválido | O valor informado não atende ao padrão (formato) exigido para o campo. |
| VAL-010 | Digits | Quantidade de dígitos inválida | O valor informado não possui a quantidade de dígitos inteiros e/ou decimais esperada. |
| VAL-011 | Email | E-mail inválido | O endereço de e-mail informado não é válido. |
| VAL-012 | Positive | Valor deve ser positivo | O valor informado deve ser um número positivo (maior que zero). |
| VAL-013 | PositiveOrZero | Valor deve ser positivo ou zero | O valor informado deve ser um número positivo ou zero. |
| VAL-014 | AssertTrue | Condição não atendida | A condição de validação (assert true) não foi atendida pelo valor informado. |
| VAL-015 | AssertFalse | Condição atendida indevidamente | A condição de validação (assert false) foi atendida quando não deveria. |
| VAL-000 | `_Desconhecido` | Erro de validação não categorizado | O tipo de validação aplicado não possui uma categoria específica. |

Resolução de `GET /observabilidade/erros?codigo=X` (`ErroService.buscarPorCodigo`): primeiro `ProblemType.fromCodigo` (só REG/CAL com `codigoErro`; título e `descricao` do catálogo 13.2), depois `CodigoValidacao.fromCodigo`; nenhum dos dois: 404 sem corpo. A comparação é exata e sensível a maiúsculas.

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

[revisado] Como os argumentos saem (capturado): `LocalDate` com `%s` vira ISO (`2026-01-01`); `BigDecimal` com `%s` usa `toString()` (a base `200` do JSON entrou com escala 0 e saiu `200`; o IS calculado saiu `187` e o informado `12`); o `(%s)` final das mensagens de classificação/situação/NCM/NBS saiu `(CBS e IBS)` nas capturas (origem exata do texto, a confirmar na camada de dados; é o rótulo do tributo da consulta). Exemplos reais: `NCM de código 99999999 não encontrada para a data 2026-01-01`; `Classificação tributária não encontrada para código 999999 e data 2026-01-01 (CBS e IBS)`; `NCM de código 24021000 não vinculada à Classificação Tributária de código 200003 (CBS e IBS)`; `Dados da tributação regular devem ser informados para cClassTrib 550001 e CST 550`; `A base de cálculo de CBS e IBS informada 200 difere da soma da base de cálculo do Imposto Seletivo 187 com o Imposto Seletivo informado 12`; `UF de sigla RX não encontrada`; `Município de código 9999990 não encontrado`; `Dados do Imposto Seletivo devem ser informados para NCM 24021000 e data 2027-01-01`. O texto de `Teste_validacao_1` bate com a tabela acima.

Casos especiais:
- `AliquotaNegativa`: usa a mensagem conforme o argumento "referencia", "padrao" ou "aplicavel"; padrão "Alíquota não pode ter valor negativo".
- `AliquotaReferenciaNaoEncontrada`: duas formas (com e sem id/data).
- `TributoSituacaoTributariaNaoEncontrada` (arquivo `TributoSituacaoTributariaNaoEncontradoException`): o formato tem `s%` no lugar de `%s` (`Tributo com id s% não encontrado...`). Com `String.format`, `% n` é uma conversão inválida (flag espaço com `n`), então construir a exceção lança uma `IllegalFormatException` ([revisado] pela leitura do JDK, a subclasse é `IllegalFormatFlagsException` com flags `" "`, pois `%n` não admite flags; o doc original citava `FormatFlagsConversionMismatchException`, que não se aplica) e vira HTTP 500 genérico (`Erro de sistema não previsto`, `detail` = mensagem da `IllegalFormatFlagsException`, a confirmar o texto exato) em vez de 404 CAL-012. Não foi possível confirmar por execução: nenhuma entrada acessível pela API força `TributoSituacaoTributariaService.java:27` (falta de linha em `TRIBUTO_SITUACAO_TRIBUTARIA`). O port deve decidir se replica o 500.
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

Mapa dos 43 tratamentos (flags: S=incompat. suspensão, D=exige desoneração, R=% redução, A=ajuste, M=monofasia): todos têm R=1. S=1 e D=1 só no 22 (Suspensão). D=1 também em 38, 39 e 41. A=1 em 23-31, 33-37, 41 e 42. M=1 em 23-28 e 41. Tratamentos 1 e 2 são do IS. Tratamento 17 usa `baseCalculoInformada*0.5` (redução de base); 40 usa `(...)*(1-100/100)` (base zero); [revisado, conferido na base gerada pelo Flyway] `quantidade` é a base nos tratamentos 23 a 28 e 41 (não só no 41); 42 zera tudo (alíquota, efetiva, base, calculado e devido = `0`). Têm alíquota `0` os tratamentos 22, 32, 33, 38, 39, 41 e 42 (o 41 tem efetiva `aliquota`; os demais, exceto o 42, efetiva padrão). Os tratamentos 3 a 21 (exceto 17, base `*0.5`), 29 a 31, 34 a 37 e 43 compartilham as expressões "padrão" (alíquota `aliquota`, efetiva com redução e redutor, base `baseCalculoInformada-impostoSeletivoInformado+impostoSeletivoCalculado`, calculado `baseCalculo*aliquotaEfetiva`, devido `tributoCalculado`).

Tipos de alíquota por classificação (`CLTR_TIPO_ALIQUOTA`): Padrão 62; Sem alíquota 82; Alíquotas Combinadas (IS) 29; Uniforme setorial 8; Fixa 7; Uniforme nacional (referência) 5.

Situações tributárias relevantes (`SITUACAO_TRIBUTARIA`, flags `SITR_IND_G*`): `gIBSCBS` = 1 para 000, 010, 011, 200, 220, 221, 222, 510, 515, 550, 830; `gIBSCBSMono` = 1 só para 620; `gRed` = 1 para 011, 200, 515; `gDif` = 1 para 510 e 515; 800 (transfCred), 810 (ZFM), 811 (ajuste) e demais sem grupo. `TRIBUTO`: 1 IS (início 2027-01-01), 2 CBS, 3 IBSUF, 4 IBSMun (início 2026-01-01).

Parâmetros de data/versão atuais: redutor compra gov = 0 (2026+); transferência CBS (seção 8); referência 2026 (seção 7.1). O comportamento para 2027 em diante depende de alíquotas nominais informadas ou de cargas futuras de `ALIQUOTA_PADRAO`.

## 16. NFS-e: POST /api/calculadora/nfse/base-calculo

`NfseController.java:60-68` e `domain/service/nfse/NfseService.java:62-94` (helpers `:266-324` [revisado: era `:263-312`]). [revisado, CORRIGIDO por execução] O doc original dizia "SEM `@Valid`: as anotações do input não valem". É FALSO: o controller concreto não tem `@Valid`, mas o parâmetro da interface `NfseControllerOpenApi.java:69` tem, e a validação roda ANTES do serviço. Regras do input (`NfseBaseCalculoInput.java`): `anoFatoGerador` `@NotNull @Positive` (Integer); `valorServico` `@NotNull @Positive` (BigDecimal, estritamente > 0); `descontoIncondicional`, `vCalcReeRepRes`, `vCalcDedRedIBSCBS`, `iss`, `pis`, `cofins` `@PositiveOrZero`. Capturados (HTTP 400, `title` `Campos inválidos.`, `type` slug de ERRO_SISTEMA, formato de 13.1): `{}` gera `[valorServico: must not be null] [anoFatoGerador: must not be null] ` (ordem não determinística); `valorServico:-5` gera `[valorServico: must be greater than 0] `; `anoFatoGerador:0` gera `[anoFatoGerador: must be greater than 0] `; `descontoIncondicional:-5` gera `[descontoIncondicional: must be greater than or equal to 0] `. Logo valores negativos SÃO barrados (400), exceto quando o campo é `null` explícito (ver abaixo, 500).

Entrada `NfseBaseCalculoInput`: `anoFatoGerador`, `valorServico`, `descontoIncondicional`, `vCalcReeRepRes`, `vCalcDedRedIBSCBS`, `iss`, `pis`, `cofins` (nessa ordem em `api/model/input/nfse/NfseBaseCalculoInput.java`; os seis últimos com padrão ZERO, `anoFatoGerador` e `valorServico` sem padrão). [revisado] Um `null` explícito no JSON sobrescreve o padrão (Jackson atribui o campo) e passa pela bean validation (`@PositiveOrZero` aceita null); o `Map.of("PIS", pis, "COFINS", cofins)` em `NfseService.java:67-69` lança NPE sem mensagem. Capturado: `{"anoFatoGerador":2026,"valorServico":100,"pis":null}` gera HTTP 500 com corpo `{"type":"http://rtc-regular/errors/erro-de-sistema-nao-previsto","title":"Erro de sistema não previsto","status":500,"instance":"/api/calculadora/nfse/base-calculo","timestamp":"..."}` (sem `detail`). O mesmo para `cofins` ou `iss` nulos (o `Map.of` do ISS está em `:73-75`; `descontoIncondicional`, `vCalcReeRepRes` e `vCalcDedRedIBSCBS` nulos estouram NPE em `.add(...)` na soma, `:80-86`, mas só depois das validações de ano; a ordem exata de qual NPE vem primeiro não altera o status 500). Números JSON como string (`"2026"`, `"10.10"`) são coagidos; decimal em campo Integer (`2026.5`) é truncado (`2026`).

Sequência:
1. `ano < 2026`: `CampoInvalidoException` (400, REG-024), `O ano do fato gerador deve ser 2026 ou superior`.
2. `ano >= 2027` e `pis` ou `cofins` diferente de 0: `CampoInvalido` `Os seguintes campos não podem ser informados a partir de 2027: COFINS, PIS` (nomes em ordem alfabética, listando só os violados).
3. `ano >= 2033` e `iss != 0`: mesmo padrão com 2033.
4. `baseCalculo = valorServico - (descontoIncondicional + vCalcReeRepRes + vCalcDedRedIBSCBS + pis + cofins + iss)`, aritmética simples sem reescalar.
5. Negativa: `CampoInvalido` `Base de cálculo não pode ser negativa. Valores que não integram a base são maiores que o valor do serviço.`

[revisado] Todos os 400 abaixo foram capturados: `type` `http://rtc-regular/errors/campo-invalido`, `title` `Campo inválido`, `status` 400, `instance` `/api/calculadora/nfse/base-calculo`. Detalhes (`detail`) confirmados: ano 2025: `O ano do fato gerador deve ser 2026 ou superior`; ano 2027 com pis=1 e cofins=2: `Os seguintes campos não podem ser informados a partir de 2027: COFINS, PIS`; com só cofins: `... 2027: COFINS`; ano 2033 com iss=3 (sem pis/cofins): `Os seguintes campos não podem ser informados a partir de 2033: ISS`; ano 2032 com iss=3: 200 `{"baseCalculo":97}`; ano 2033 com iss=3 E pis=1: só o erro de PIS (a checagem de PIS/COFINS, de 2027, vem ANTES da de ISS, e a primeira exceção interrompe); `valorServico:10,iss:50`: `Base de cálculo não pode ser negativa. Valores que não integram a base são maiores que o valor do serviço.`. A comparação "diferente de zero" usa `compareTo` (0.00 conta como zero). Base exatamente zero é aceita (200 com `0.00`).

Saída: `{ "baseCalculo": <número JSON> }` (BigDecimal padrão do Jackson, sem serializer; mantém a escala do resultado). [revisado, CONFIRMADO por execução] É número JSON (não string), `Content-Type: application/json`, sem cabeçalhos X-CALC (o controller só faz `ResponseEntity.ok(body)`). A escala é a da subtração Java (`BigDecimal.subtract` => `max(escala_a, escala_b)`), sem arredondar. Capturado: `valorServico:1000.00,descontoIncondicional:10.5,iss:50,pis:16.5,cofins:76` gera `{"baseCalculo":847.00}`; `valorServico:100,iss:0.005` gera `{"baseCalculo":99.995}`; `valorServico:1.50,iss:1.50` gera `{"baseCalculo":0.00}`; `1.500` menos `1.5` gera `{"baseCalculo":0.000}`; `valorServico:1E+3` gera `{"baseCalculo":1000}` (a soma com ZERO escala 0 elimina escala negativa, então nunca sai notação científica por escala negativa). NOTAÇÃO CIENTÍFICA OCORRE para valores pequenos: `valorServico:0.0000001` gera `{"baseCalculo":1E-7}` (o Jackson escreve `BigDecimal.toString()`, que usa expoente quando a escala > 0 e o expoente ajustado < -6). O port deve serializar com a mesma regra do `BigDecimal.toString()` (seção 2) e não com `toPlainString`.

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
9. [revisado] `ObservabilidadeController` sem `@Valid` (confirmado: a interface OpenAPI também não o tem). `NfseController` NÃO é "sem `@Valid`": o `@Valid` está no parâmetro da interface `NfseControllerOpenApi.java:69` e a validação roda (confirmado por execução, seção 16).
10. Datas no SQLite como TEXT `yyyy-MM-dd` comparadas lexicograficamente (`date_class=TEXT&date_string_format=yyyy-MM-dd`).
11. Duplicata `ProblemType` em dois pacotes.
12. Typo `id s%` na mensagem de `TributoSituacaoTributariaNaoEncontradoException`. [revisado] A exceção só é construída em `TributoSituacaoTributariaService.java:27`, chamada somente por `DadosAbertosService.java:315` (GET `/dados-abertos/fundamentacoes-legais`), nunca pelo `POST /regime-geral`; o `idTributo` é sempre `null` ali. Verificado por execução: o GET com `data` 2025-06-01 (lista vazia), 2026-01-01, 2026-06-01 e 2027-06-01 responde 200 sem erro, e a consulta SQL na base gerada pelo Flyway não encontra fundamentação vigente sem vínculo tributo x situação (0 linhas), então o efeito do `s%` (provável `IllegalFormatFlagsException`, 500) não pôde ser provocado. Para o regime-geral o efeito do `s%` é nenhum.
14. REG-026 e REG-034 compartilham o slug `base-calculo-inconsistente` (`ProblemType.java`), logo o mesmo `type` URI.
13. Mensagem de `HttpMessageNotReadable` é texto do Jackson (replicar exatamente em Rust é impraticável; decidir o que o port promete).

## 19. Pendências "a confirmar" (resumo)

- [revisado] Semântica dos literais e da aritmética do JEXL: resolvida por execução para `0.5`, `1.00`, `100` e para os resultados exatos (seção 3). Restam como "não observável por HTTP": o valor numérico de `(1-100/100)` (cst 410 não tem grupo) e o `MathContext` de `add/subtract/multiply` acima de 34 dígitos.
- [revisado] `instance` no ProblemDetail: CONFIRMADO por execução; todas as respostas de erro trazem `type`, `title`, `status`, `detail`, `instance` (= `"/api/calculadora/regime-geral"`, caminho completo com `/api`) e `timestamp` (ISO-8601 UTC com nanossegundos, ex. `2026-12-18T16:54:30.579604107Z`). [revisado] Locale das mensagens do Bean Validation: RESOLVIDO por execução (inglês padrão do Hibernate Validator, exceto a explícita `Informar somente dígitos`; seção 12.1).
- [revisado] Linha de `VERSAO_BASE_DADO` do `X-CALC-DB-VERSION`: RESOLVIDO (linha de maior `VRBD_ID`, `findTopByOrderByIdDesc`; valor real `V0059`; seção 1). Outros itens resolvidos por execução nesta revisão: texto do `HttpMessageNotReadable` (prefixo `JSON parse error: `), saída da NFS-e é número JSON e pode vir em notação científica (`1E-7`), `@Valid` da NFS-e VALE, status 404 para as exceções `EntidadeNaoEncontrada` (13.2.2).
- [revisado] Ainda a confirmar: (a) corpo/HTTP reais de valor negativo na serialização de saída (nenhuma entrada conhecida produz negativo); (b) a ORDEM das violações de Bean Validation é NÃO determinística (duas chamadas iguais deram ordens diferentes): testar por conjunto, não por string; (c) o `timestamp` varia (não comparar); (d) a origem do texto `(CBS e IBS)` nas mensagens de NCM/classificação.

### 19.1 Pendências da implementação em Rust (`src/dados/regular`)

Resultado da paridade: `corpus/regular` 53 de 53 e `corpus/calculo` 588 de 588 (14 casos marcados `nao_deterministico` têm só status e cabeçalhos conferidos, porque o próprio Java varia o corpo entre repetições; 7 comparam as violações de Bean Validation como conjunto, pela ordem não determinística do Hibernate Validator).

- `// A CONFIRMAR` `expr.rs`: o JEXL só arredonda a 34 dígitos (DECIMAL128) produtos e somas acima disso; nenhuma entrada válida chega lá. As 31 expressões distintas das 7 colunas `TRTR_EXPRESSAO_*` do banco V0059 são reconhecidas (teste `expressoes_do_banco_sao_reconhecidas`); expressão fora desse conjunto fechado gera CAL-008 explícito, não é avaliada.
- `// A CONFIRMAR` `calculo.rs`: monofasia (gMono) é inalcançável com o V0059, porque todo tratamento com monofasia tem ajuste e cai em CAL-007 antes; o ramo não foi exercitado.
- `// A CONFIRMAR` `leitura.rs`: mensagens do Jackson para número malformado (`01`, `1.`), literal errado (`tru`) e erro dentro de nome de campo não foram vistas no corpus; caem numa mensagem genérica. Os demais textos (fim de entrada, aspas simples, vírgula final, comentário, `<`, UTF-8 inválido, BOM, só o primeiro valor da raiz) batem com o corpus.
- Valor negativo na serialização de saída: nenhuma entrada conhecida produz negativo; formato real não confirmado.
- Desempenho de números com expoente enorme (`1E999999`): só o caso de NFS-e com parcelas todas zero tem atalho (resultado idêntico ao do Java, que devolve o inteiro de ~1 milhão de dígitos); outros caminhos com expoente enorme não foram otimizados.
- Testes Java que dependem de classificações ausentes do banco V0059 (`Teste_510002_1`, `Teste_totais_1`, que usa `510002`, `620001` e IS `000000`) não rodam contra o V0059; o Java os executa com outro banco. Ficam registrados como PENDENTE em `tests/regime_regular_java.rs`.
- Já cobertos por `tests/regime_regular_java.rs`: 17 entradas `calculoscorretos` com valores literais, `Teste_totais_1` (quando a classificação existe), regressão `Teste_Varios_Itens` contra o gabarito, `Teste_indicador_gRed_1..4`, `Teste_000001_EquivalenciaAliquotasNominais`, `Teste_000001_9` (o Java afirma `234.0225` no objeto de domínio; pela rota a saída é formatada com 2 casas, `234.02`) e os casos que passam por `calcularTributos` de `Teste_tpdoc_2`, `_3` (permissivo), `_7` e `_8`.
- Pendentes, um a um: `Teste_620001_1` (monofasia: a classificação existe no V0059, mas o motor devolve `erro-falta-implementacao`/CAL-007, porque todo tratamento com monofasia tem ajuste; o Java testa com outro banco; `// A CONFIRMAR`); `Teste_510002_1` e `Teste_totais_1` (classificação `510002` e IS `000000` ausentes do V0059); os casos RIGIDO de `Teste_tpdoc_3` (chamam `validacaoNomenclaturaService.validar` direto, sem rota); `tpdoc_1`, `_4`, `_5`, `_6`, `_9` (não verificados um a um nesta rodada); testes de compras governamentais (cenários já cobertos por `corpus/regular`). As 56 asserções que comparam com valores calculados dentro do próprio teste (IS regular, `tr.getV...`) também ficaram de fora; não foram inventados valores.
