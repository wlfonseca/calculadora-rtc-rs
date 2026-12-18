# Camada de dados e consultas de dados abertos (regime regular, v1.6.1)

Escopo: banco SQLite (flyway), repositórios, serviço `DadosAbertosService`, controlador `DadosAbertosController`, saídas JSON, cache, tratamento de erros e `/versao` do regime regular. Não cobre cálculo (`/regime-geral`), NFS-e (`/nfse/*`, que usam `IndicadorOperacaoRepository`), XML nem Simples Nacional.

Fonte: `scratchpad/rtc2/regular` (commit `150cccb…`, versão 1.6.1). Todos os caminhos abaixo são relativos a `regular/`; `J/` abrevia `src/main/java/br/gov/serpro/rtc/`. Leitura estática do Java: **não há JDK nesta máquina, então nada do Java foi executado**. O que depende de comportamento de biblioteca (Hibernate, sqlite-jdbc, Spring) está marcado "a confirmar" e entra na lista da seção 12.

Convenção: "linha" é `arquivo:linha` do Java. Trechos entre aspas são literais do código.

## 1. Resposta curta às perguntas do escopo

| Pergunta | Resposta |
|---|---|
| Como o banco é gerado? | Pelo Flyway (plugin Maven), a partir de `flyway/sql/**`. Não há `.db` no repositório. Comando em `README.md:88-90`. Detalhe na seção 2. |
| O port pode abrir o mesmo `calculadora-pro.db` somente leitura? | **Sim, e é o caminho recomendado.** O próprio Java abre com `mode=ro` (`src/main/resources/application-offline.yml:21`). Condições na seção 2.4. |
| Há consulta que muda de resultado com a ordem? | Sim: várias não têm `ORDER BY` (seção 11). A ordem sai do plano do SQLite; reproduzir exige o mesmo `.db` e validar contra corpus. |
| O cache muda respostas? | Não. O banco é imutável e os caches são só desempenho (seção 9). Portar sem cache é aceitável para paridade. |
| Onde há "bug" que o port precisa copiar? | Seção 11 (armadilhas de paridade). Exemplos: `dataAtualizacao` do Imposto Seletivo sempre omitido; `aliquotaPropria` já vem com a forma de aplicação resolvida; dois formatos de `Cache-Control`. |

## 2. Como o banco é gerado e aberto

### 2.1 Geração (Flyway)

- Configuração: `flyway/flyway-pro.conf` (linhas 1-6): `flyway.url=jdbc:sqlite:file:./calculadora/db/calculadora-pro.db?date_class=TEXT&foreign_keys=ON`, `flyway.locations=filesystem:./flyway/sql`, `flyway.baselineOnMigrate = true`, `flyway.mixed=true` (DDL e DML na mesma migração).
- Execução: `./mvnw flyway:migrate -Dflyway.configFiles=./flyway/flyway-pro.conf` (`README.md:88-90`). O README avisa que sem o arquivo gerado o perfil `offline` não sobe (`README.md:77-81`; [revisado] o doc dizia 76-80).
- Ordem de aplicação (uma única conexão, o que importa para os `PRAGMA`):
  1. `flyway/sql/criacao/beforeMigrate.sql` (callback, roda uma vez): `PRAGMA encoding='UTF-8'` (l.13), `foreign_keys=ON` (l.17), **`journal_mode=DELETE`** (l.23, fica gravado no arquivo), `synchronous`, `temp_store`, `cache_size`, `page_size=4096`, `mmap_size`, `recursive_triggers=ON`, `case_sensitive_like=OFF`, `trusted_schema=ON`.
  2. `flyway/sql/criacao/B0001__sistema_tributario_completo.sql` (baseline, 42.788 linhas): liga `foreign_keys=OFF` no início e ON no fim (l.14-ss); cria o esquema inicial e carrega dados (NCM, NBS, UF, município etc.).
  3. `flyway/sql/manutencao/V0002 … V0059` (58 arquivos; não existe `V0001`). Cada uma deve inserir uma linha em `VERSAO_BASE_DADO` (comentário padrão no cabeçalho). A última é `V0059__habilitacao_820.sql` (`VRBD_VERSAO_BASE_DADO='V0059'`, descrição `'Habilitação de 820 para NFSe.'`, data `datetime('2026-09-30')`).
  4. `flyway/sql/criacao/afterMigrate.sql` (callback após migrar): recria `ALIQUOTA_AD_REM` e `ALIQUOTA_AD_VALOREM` **sem NOT NULL no valor** e **zera o valor onde `TBTO_ID = 1`** (Imposto Seletivo) (l.19-92); cria os índices de vigência `idx_*_vigencia` (l.98-132); roda `PRAGMA integrity_check`, `foreign_key_check`, **`ANALYZE`** (l.158) e `PRAGMA optimize` (l.161).
- Efeito do `ANALYZE`: o arquivo final contém `sqlite_stat1`. O planejador do SQLite passa a escolher índices com base nessas estatísticas. Isso afeta a ordem das consultas sem `ORDER BY` (seção 11).
- [revisado] **O `.db` final foi gerado nesta revisão** (fora do Flyway, só para conferir o esquema): `sqlite3` do Python, uma conexão, `executescript` na ordem `beforeMigrate.sql`, `B0001`, `V0002…V0059`, `afterMigrate.sql`, com `PRAGMA foreign_keys=OFF` antes de cada arquivo `B0001`/`V*` (com FK ligada, sete migrações `V0011, V0013, V0027, V0035, V0041, V0042, V0048` falham com `FOREIGN KEY constraint failed`; os próprios scripts dizem que o `B0001` tem problemas de FK e que o Flyway o aplica fora de transação). Resultado: nenhum erro, `PRAGMA foreign_key_check` vazio, `journal_mode=delete`, `page_size=4096`, 5.464.064 bytes (SQLite 3.53.4), 59 linhas em `VERSAO_BASE_DADO` (última `V0059`), 119 itens de índice em `sqlite_master` (inclui autoíndices), `sqlite_stat1` (108 linhas) e `sqlite_stat4`. O `.db` do Flyway real terá também a tabela `flyway_schema_history` (não lida pela aplicação) e estatísticas geradas pelo SQLite embutido no sqlite-jdbc da versão usada; as estatísticas podem diferir das daqui. Validação contra o serviço Java real (VM do Prumo): `/versao`, `/ufs`, `/ufs/municipios`, `/situacoes-tributarias/imposto-seletivo`, `tiposDfeClassificacao` da classificação `000001`/`200003`, `/classificacoes-tributarias/nbs`, `/redutores-compra-governamental` e `/transferencias-cbs` deram **exatamente** o mesmo conteúdo e a mesma ordem que o `.db` gerado aqui (seção 11.1). Receita reproduzível: `/private/tmp/claude-501/s/235483886153/scratchpad/dbgen/gen.py` (scratchpad da sessão; pode ser apagado, a receita está descrita acima).

### 2.2 Abertura em tempo de execução

- Perfil `offline` (único arquivo de configuração principal: `src/main/resources/application-offline.yml`): `spring.datasource.url: jdbc:sqlite:file:./calculadora/db/${application.db.filename}?mode=ro&date_class=TEXT&date_string_format=yyyy-MM-dd` (l.21); `application.db.filename: calculadora-pro.db` (l.8); dialeto `org.hibernate.community.dialect.SQLiteDialect` (l.26).
- `DatabaseValidator` (que exigiria sufixo `-pro.db` nos perfis `pro`/`offline`) está com `@Component` comentado: `J/config/db/DatabaseValidator.java:15-16`. Não valida nada hoje.
- Testes usam o mesmo `.db` (`src/test/resources/application-testes.yml:4,17`). Um comentário de teste diz "Estamos assumindo o uso de calculadora-pro.db, com o script bash run-tests.sh" (`Teste_dadosabertos_9_classificacoesTributariasPorCst.java`).
- Contexto de servlet `/api` (`application-offline.yml:86`), porta 8080 (l.84). O prefixo real das rotas é `/api/calculadora/dados-abertos/...`. Compressão ligada para `application/json` ≥ 1024 bytes (l.91-94). [revisado] Observado em execução: respostas minúsculas (`/versao`, ~160 bytes; `/observabilidade/erros`) também saíram `content-encoding: gzip` + `transfer-encoding: chunked` quando o cliente enviou `Accept-Encoding` (o limite de 1024 não vale quando o Tomcat não conhece o `Content-Length` antes de comprimir). É detalhe de transporte; o corpo descomprimido é o que importa para a paridade, e o port não precisa comprimir. Cabeçalhos completos da resposta de `/versao`: `cache-control: no-cache, no-store, max-age=0, must-revalidate`, `content-type: application/json`, `expires: 0`, `pragma: no-cache`, `vary: origin,access-control-request-method,access-control-request-headers,accept-encoding`, `x-content-type-options: nosniff`, `x-frame-options: SAMEORIGIN`, `x-xss-protection: 0`, `keep-alive: timeout=60`.

### 2.3 Convenções de tipo do banco

- **Datas são `TEXT`** no formato `AAAA-MM-DD`. Todo filtro de vigência compara texto. O Java liga `date_class=TEXT` e `date_string_format=yyyy-MM-dd`, então o parâmetro `:data` vai como string `AAAA-MM-DD`. O port deve ligar o parâmetro como texto, nunca como inteiro/julian.
- Exceção importante: `VERSAO_BASE_DADO.VRBD_DATA` guarda `datetime('2026-09-30')`, isto é `'2026-09-30 00:00:00'`. O Java converte para `LocalDate` e imprime `AAAA-MM-DD` (seção 10.1).
- Booleanos são `INTEGER` 0/1 (muitos com `CHECK (… IN (0,1))`).
- Valores monetários e percentuais são `REAL` (ponto flutuante de 8 bytes). Entram no Java como `BigDecimal` (seção 5).
- Códigos (`NCM_CD`, `NBS_CD`, `CLTR_CD`, `SITR_CD`) são `TEXT` e preservam zeros à esquerda. `MUNI_CD`, `UF_CD` e ids são `INTEGER`.
- A "vigência" tem sempre o padrão `INICIO <= data AND (FIM IS NULL OR FIM >= data)`, escrito de duas formas equivalentes: `:data BETWEEN INICIO AND COALESCE(FIM, :data)` ou `INICIO <= :data AND (FIM IS NULL OR FIM >= :data)`. Ambas são inclusivas nos dois extremos.

### 2.4 O port pode abrir o mesmo arquivo? Condições

Sim. Condições para a paridade:

1. **Somente leitura de verdade**: abrir com `SQLITE_OPEN_READ_ONLY` (ou URI `file:…?mode=ro`; `immutable=1` se o arquivo ficar em mídia só-leitura). Como o `journal_mode=DELETE` está gravado no arquivo (`beforeMigrate.sql:23`), não nascem `-wal`/`-shm`. O comentário do próprio `beforeMigrate.sql:19-22` explica a escolha.
2. **Fixar o arquivo do corpus**: o `.db` não está no repositório. Gerar uma vez com o flyway do original, registrar o SHA-256 e a versão `VRBD_VERSAO_BASE_DADO` (esperado `V0059`) junto do corpus. Sem isso, "igual ao Java" não é verificável.
3. **Mesmo SQL, mesmos parâmetros**: usar o SQL do apêndice A (exato do Java). Para as consultas JPQL, a seção 4 traz o SQL equivalente derivado (marcado "derivado"; o texto que o Hibernate gera não foi capturado).
4. **Funções SQL usadas** (todas nativas do SQLite, sem extensão): `LOWER`, `UPPER`, `SUBSTR` (o HQL `SUBSTRING(x,1,n)` vira `substr`), `LENGTH`, `COALESCE`, `LTRIM(x,y)`, `RTRIM(x,y)` (duas formas com conjunto de caracteres), `REPLACE`, `EXISTS`, `LIKE`, `LIMIT`, `DISTINCT`. Um SQLite embutido recente (rusqlite com `bundled`) atende. `case_sensitive_like` é pragma de conexão: o padrão (OFF) já coincide com o valor usado na geração.
5. **Ordem**: ver seção 11. Onde não há `ORDER BY`, não presumir; capturar a ordem do Java no corpus e só então fixar `ORDER BY` explícito.
6. **Tamanho**: o `.db` do baseline sem as migrações V tem 3,7 MB (medido na geração parcial desta análise); [revisado] o final gerado na revisão tem 5,2 MB (5.464.064 bytes). Carregar em memória ou usar `mmap` é decisão de desempenho, sem efeito na resposta.
7. **Licença/distribuição do arquivo**: embutir o `.db` no binário ou na imagem `scratch` é uma decisão do projeto; as fontes dos scripts são MIT. "A confirmar" se o conteúdo de NCM/NBS tem restrição própria.
8. [revisado] **Resposta direta: sim, o port pode abrir o mesmo `calculadora-pro.db` somente leitura**, e o Java já faz isso (`mode=ro`). Nada na aplicação escreve no arquivo: não há `INSERT/UPDATE/DELETE`, `@Modifying` nem DDL em tempo de execução (os únicos repositórios são leituras; `spring.jpa.hibernate.ddl-auto` não está definido no `application-offline.yml`), e `sql.init.mode: embedded` não executa nada contra SQLite (só vale para banco embutido). Cuidados no port: (a) abrir com `SQLITE_OPEN_READ_ONLY` e, se o arquivo estiver em volume só-leitura, `immutable=1` (ou `nolock=1`); (b) não rodar `PRAGMA optimize`, `ANALYZE`, `journal_mode` nem `VACUUM` na conexão (todos tentam escrever e falham em `ro`); (c) com `journal_mode=DELETE` gravado no arquivo, um `-journal` quente deixado por um processo morto exigiria recuperação, que um `ro` não faz; o `.db` entregue nunca tem journal, então basta conferir que `calculadora-pro.db-journal` não existe ao lado; (d) múltiplas conexões/threads de leitura simultâneas são seguras (pool de leitura ou uma conexão por thread); (e) a **versão do SQLite** do port influencia o plano e, portanto, a ordem de listas sem `ORDER BY` (seção 11.1): o plano depende de `sqlite_stat1` (gravado no arquivo, vale para qualquer cliente) e de `sqlite_stat4`, que só é usado se o SQLite do cliente tiver sido compilado com `ENABLE_STAT4`; fixe a versão (rusqlite `bundled`) e compare com o corpus.

## 3. Esquema SQLite (estado final esperado)

Limitação desta análise: **não foi possível gerar o `.db` final aqui**. O ambiente bloqueia comandos que contenham `DROP TABLE` (política de segurança do time), e três scripts do flyway têm esse comando (`afterMigrate.sql`, `V0011…sql:1364`, `V0030…sql`). Foi gerado apenas o baseline (`B0001`) num arquivo temporário para ler o esquema; as migrações V foram lidas estaticamente (`grep` de `CREATE`/`ALTER`/`DROP`). O esquema abaixo é, portanto, **derivado** do baseline mais os DDL das migrações. A conferência definitiva é `sqlite3 calculadora-pro.db ".schema"` no `.db` gerado pelo Flyway (item 12.1).

Tabelas lidas pelas rotas de dados abertos (colunas e tipos; `PK` = chave primária; `FK` = chave estrangeira declarada):

### 3.1 Cadastros e nomenclaturas

| Tabela | Colunas (tipo) | Chaves/índices | Origem |
|---|---|---|---|
| `UF` | `UF_CD` INTEGER PK; `UF_NOME` TEXT; `UF_SIGLA` TEXT | `idx_uf_sigla` (baseline). 28 linhas, `UF_CD` de 11 a 99; `99 = EXTERIOR/EX` | B0001 |
| `MUNICIPIO` | `MUNI_CD` INTEGER PK; `MUNI_UF_CD` INTEGER FK→UF; `MUNI_NOME` TEXT | `idx_municipio_uf_cd`, `idx_municipio_nome`. Baseline: 5.570 linhas [revisado: o baseline carrega 5.571 `MUNICIPIO`; final com `V0003` = 5.572]. `V0003` acrescenta `9999999 / 'EXTERIOR' / UF 99` | B0001, V0003 |
| `NCM` | `NCM_CD` TEXT PK; `NCM_DESCRICAO` TEXT; `NCM_INICIO_VIGENCIA` TEXT; `NCM_FIM_VIGENCIA` TEXT NULL (CHECK fim ≥ início) | `idx_ncm_codigo`, `idx_ncm_inicio_vigencia`, `idx_ncm_fim_vigencia`, `idx_ncm_vigencia(inicio,fim)`. Níveis por tamanho do código: 2, 4, 5, 6, 7 e 8 dígitos (baseline: 96, 957, 1.024, 1.657, 903, 10.504 linhas; [revisado] final após V0039: 96, 957, 1.024, 1.661, 903, 10.520) | B0001, V0039 (inclui/extingue NCM) |
| `NBS` | `NBS_CD` TEXT PK; `NBS_DESCRICAO` TEXT; `NBS_LC_116` TEXT NULL; `NBS_INICIO_VIGENCIA`; `NBS_FIM_VIGENCIA` | `idx_nbs_codigo`, vigência. Níveis: 2 a 9 dígitos (baseline: 2, 24, 2, 99, 130, 50, 10, 920 linhas por tamanho 2…9; [revisado] o final é igual) | B0001 |
| `TIPO_DFE` | `TPDF_ID` INTEGER PK; `TPDF_TIPO` INTEGER NULL (modelo do documento); `TPDF_SIGLA` TEXT; `TPDF_DESCRICAO` TEXT; `TPDF_INICIO_VIGENCIA`; `TPDF_FIM_VIGENCIA`; **`TPDF_GRDF_ID` INTEGER NOT NULL DEFAULT 1 FK→GRUPO_DFE** | `idx_tipo_dfe_vigencia` (afterMigrate:125). Criada em V0010 (carga de 18 tipos no final: `TPDF_ID`/`TPDF_TIPO`/`TPDF_SIGLA`/grupo = 1/77/'NF-e ABI'/5, 2/55/'NF-e'/1, 3/65/'NFC-e'/1, 4/57/'CT-e'/3, 5/67/'CT-e OS'/3, 6/63/'BP-e'/3, 7/83/'BP-e TA'/3, 8/93/'BP-e TM'/3, 9/66/'NF3-e'/4, 10/91/'NFS-e'/2, 11/92/'NFS-e Via'/2, 12/62/'NFCom'/4, 13/94/'DERE'/5, 14/75/'NFAg'/4, 15/76/'NFGas'/4, 16/97/'CT-e Simplificado'/3, 17/95/'DIR'/5, 18/96/'Duimp'/5; [revisado] `TPDF_TIPO` é não nulo em todas as 18 linhas, o doc dizia que 'NFe ABI' tinha `TPDF_TIPO` nulo; `TPDF_DESCRICAO` de `CT-e OS` e `Duimp` tem **espaço no final**, preservado no JSON); coluna de grupo em V0044:123 | V0010, V0044, V0048 |
| `GRUPO_DFE` | `GRDF_ID` INTEGER PK; `GRDF_DESCRICAO` TEXT; `GRDF_INICIO_VIGENCIA`; `GRDF_FIM_VIGENCIA` | Carga: 1 MERCADORIAS, 2 SERVIÇOS, 3 TRANSPORTES, 4 FATURAS, 5 DOCUMENTOS ESPECIAIS E COMÉRCIO EXTERIOR (V0044:29-ss) | V0044 |
| `TRIBUTO` | `TBTO_ID` INTEGER PK; `TBTO_NOME`; `TBTO_SIGLA`; `TBTO_ENTE_FEDERATIVO` ('UNIÃO','ESTADO','MUNICÍPIO'); vigência | Ids usados no código: 1 = Imposto Seletivo (IS), 2 = CBS, 3 = IBS UF, 4 = IBS município (comentários em `TratamentoClassificacaoRepository.java:98,101,104`; `DadosAbertosController.java:278,287,294`). Siglas usadas: `CBS`, `IBSUF`, `IBSMun`, `IS` (controlador:123,133) | B0001 |
| `UNIDADE_MEDIDA` | `UNMD_ID` PK; `UNMD_SIGLA`; `UNMD_NOME`; `UNMD_DESCRICAO`; vigência | `unidade` do NCM sai de `UNMD_SIGLA` | B0001 |

### 3.2 Situação e classificação tributária

| Tabela | Colunas (tipo) | Observações |
|---|---|---|
| `SITUACAO_TRIBUTARIA` | `SITR_ID` INTEGER PK; `SITR_CD` TEXT; `SITR_DESCRICAO` TEXT; `SITR_INICIO_VIGENCIA`; `SITR_FIM_VIGENCIA`; e, por `V0011:906-912` + `V0016:85-137` (colunas recriadas como `INTEGER NOT NULL DEFAULT 0 CHECK (… IN (0,1))`): `SITR_IND_GIBSCBS`, `SITR_IND_GIBSCBSMONO`, `SITR_IND_GRED`, `SITR_IND_GDIF`, `SITR_IND_GTRANSFCRED`, `SITR_IND_GCREDPRESIBSZFM`, `SITR_IND_GAJUSTECOMPET` | `V0011:913-915` **remove** os índices `idx_situacao_tributaria_codigo/inicio_vigencia/fim_vigencia`: não há índice em `SITR_CD` (só `idx_situacao_tributaria_vigencia`, afterMigrate:124) |
| `CLASSIFICACAO_TRIBUTARIA` | Baseline: `CLTR_ID` PK; `CLTR_CD` TEXT; `CLTR_DESCRICAO` TEXT; `CLTR_MEMORIA_CALCULO` TEXT; `CLTR_IN_APROPRIACAO_CREDITOS_ADQUIRENTES_CBS/_IBS` INTEGER; `CLTR_IN_CREDITO_PRESUMIDO_FORNECEDOR/_ADQUIRENTE` INTEGER; `CLTR_SITR_ID` FK→SITUACAO_TRIBUTARIA; `CLTR_TMES_ID` FK NULL; `CLTR_TIPO_ALIQUOTA` TEXT (CHECK: 'Padrão', 'Uniforme setorial', 'Uniforme nacional (referência)', 'Fixa', 'Sem alíquota', 'Alíquotas Combinadas (Ad Valorem e Ad Rem)'); `CLTR_CREDITO_OPERACAO_ANTECEDENTE` TEXT ('Manutenção'/'Anulação'); `CLTR_NOMENCLATURA` TEXT ('NCM','NBS','NBS ou NCM','CIB','CIB ou NCM','Não possui', NULL); `CLTR_INICIO_VIGENCIA`; `CLTR_FIM_VIGENCIA`. Acrescidas: `CLTR_IND_GCREDPRESOPER`, `CLTR_IND_GMONOPADRAO`, `CLTR_IND_GMONORETEN`, `CLTR_IND_GMONORET`, `CLTR_IND_GMONODIF`, `CLTR_IND_GESTORNOCRED` (INTEGER NOT NULL DEFAULT 0, V0016:27-79), `CLTR_ANEXO` TEXT (V0016:33), `CLTR_DATA_ATUALIZACAO` TEXT (V0026:26), `CLTR_TPRBSN` INTEGER NOT NULL DEFAULT 0 CHECK (0,1,2,3,4,5,9) (V0047:50) | Os CHECKs de `CLTR_TIPO_ALIQUOTA` e `CLTR_NOMENCLATURA` vieram do baseline; migrações posteriores (V0027-V0036) podem ter mudado os valores permitidos ("a confirmar" no `.db`). [revisado] **Conferido no `.db` final: os CHECKs de `CLTR_TIPO_ALIQUOTA` (6 valores), `CLTR_CREDITO_OPERACAO_ANTECEDENTE` e `CLTR_NOMENCLATURA` (6 valores) são exatamente os do baseline; nenhuma linha tem `CLTR_NOMENCLATURA` nula (193 classificações; 164 com `CLTR_DATA_ATUALIZACAO` preenchida, as 29 restantes são as do Imposto Seletivo); `PERCENTUAL_REDUCAO.PERE_VALOR` é `typeof real` nas 492 linhas.** `CLASSIFICACAO_TRIBUTARIA` tem ainda `CLTR_TMES_ID` FK→`TOMADOR_ESPECIFICO`. Índices: `idx_classificacao_tributaria_sitr_id`, `…_inicio_vigencia`, `…_fim_vigencia`, `idx_classificacao_tributaria_vigencia` |
| `TRIBUTO_SITUACAO_TRIBUTARIA` | `TRST_ID` PK; `TRST_SITR_ID` FK; `TRST_TBTO_ID` FK; `TRST_INICIO_VIGENCIA`; `TRST_FIM_VIGENCIA` | Índices por `TRST_SITR_ID`, `TRST_TBTO_ID`, vigência. Liga cada situação ao(s) tributo(s) |
| `TRATAMENTO_TRIBUTARIO` | Recriada em `V0011:1364-1365` (`DROP` + `CREATE`): `TRTR_ID` PK; `TRTR_DESCRICAO`; `TRTR_EXPRESSAO_ALIQUOTA`; `TRTR_EXPRESSAO_ALIQUOTA_EFETIVA`; `TRTR_EXPRESSAO_BASE_CALCULO`; `TRTR_EXPRESSAO_TRIBUTO_CALCULADO`; `TRTR_EXPRESSAO_TRIBUTO_DEVIDO`; `TRTR_EXPRESSAO_PERCENTUAL_DIFERIMENTO`; `TRTR_EXPRESSAO_VALOR_DIFERIMENTO`; `TRTR_IN_INCOMPATIVEL_COM_SUSPENSAO`; `TRTR_IN_EXIGE_GRUPO_DESONERACAO`; `TRTR_IN_POSSUI_PERCENTUAL_REDUCAO`; `TRTR_IN_POSSUI_AJUSTE`; `TRTR_IN_POSSUI_REDUTOR` (INTEGER NOT NULL); vigência; `TRTR_IN_POSSUI_MONOFASIA` INTEGER NOT NULL DEFAULT 0 | As colunas `TRTR_EXPRESSAO_*` pertencem ao cálculo (outro documento). Dados abertos usam só `TRTR_DESCRICAO`, `TRTR_IN_INCOMPATIVEL_COM_SUSPENSAO`, `TRTR_IN_EXIGE_GRUPO_DESONERACAO` e `TRTR_IN_POSSUI_PERCENTUAL_REDUCAO` |
| `TRATAMENTO_CLASSIFICACAO` | `TRCL_ID` PK; `TRCL_CLTR_ID` FK; `TRCL_TRTR_ID` FK; vigência | Liga classificação ↔ tratamento. Sem índice próprio em `TRCL_CLTR_ID` no baseline (só vigência) |
| `PERCENTUAL_REDUCAO` | `PERE_ID` PK; `PERE_CLTR_ID` FK; `PERE_TBTO_ID` FK; `PERE_VALOR` REAL NOT NULL; vigência | Valores existentes no baseline: 0.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 100.0 (medido). [revisado] Final: 492 linhas, mesmos 8 valores (`typeof real`); **só há o índice de vigência `idx_percentual_reducao_vigencia`; não há índice em `PERE_CLTR_ID`** |
| `FUNDAMENTACAO_LEGAL` | `FDLG_ID` PK; `FDLG_TEXTO`; `FDLG_TEXTO_CURTO`; `FDLG_REFERENCIA_NORMATIVA`; vigência | |
| `FUNDAMENTACAO_CLASSIFICACAO` | `FDCL_ID` PK; `FDCL_CLTR_ID` FK; `FDCL_FDLG_ID` FK; vigência | `idx_fundamentacao_classificacao_cltr_id` + vigência |
| `TIPO_DFE_CLASSIFICACAO` | `TDCL_ID` PK; `TDCL_CLTR_ID` FK; `TDCL_TPDF_ID` FK; vigência | Criada em V0010:91-ss (sem índice por `TDCL_CLTR_ID`; só o de vigência vem do afterMigrate:126) |
| `NCM_APLICAVEL`, `NBS_APLICAVEL` | `NCMA_ID`/`NBSA_ID` PK; `*_NCM_CD`/`*_NBS_CD` TEXT (sem FK, comentada); `*_CLTR_ID` FK; `*_ANXO_ID` FK NULL; vigência | Códigos aplicáveis podem ser prefixos (comparação por `SUBSTR(:cod,1,LENGTH(coluna))`) |
| `EXCECAO_NCM_APLICAVEL`, `EXCECAO_NBS_APLICAVEL` | `ENCM_ID`/`ENBS_ID` PK; `*_NCM_CD`/`*_NBS_CD` TEXT; `*_NCMA_ID`/`*_NBSA_ID` FK; vigência | |
| `ANEXO` | `ANXO_ID` PK; `ANXO_NUMERO`; `ANXO_DESCRICAO`; `ANXO_NUMERO_ITEM`; `ANXO_TEXTO_ITEM`; vigência | Entidade existe (`Anexo.java`); não é lida pelas rotas de dados abertos |

### 3.3 Alíquotas

| Tabela | Colunas (tipo) | Observações |
|---|---|---|
| `ALIQUOTA_REFERENCIA` | `ALRE_ID` PK; `ALRE_VALOR` REAL NOT NULL; `ALRE_INICIO_VIGENCIA`; `ALRE_FIM_VIGENCIA`; `ALRE_TBTO_ID` FK | Exemplos (baseline): `(1, 0.9, tributo 2, 2026-01-01)`, `(2, 0.1, 3, 2026-01-01)`, `(3, 0.0, 4, 2026-01-01)`, `(4, 8.4, 2, 2027-01-01)`, `(5, 0.05, 3, 2027-01-01)`. **[revisado] As linhas de 2027 em diante não existem no `.db` final**: `V0053:67-71` apaga `ALIQUOTA_REFERENCIA` dos tributos 2, 3, 4 com início > 2026-12-31 e `V0053:88-91` fecha as de 2026 em `2026-12-31`. Confirmado em execução (V0059): `/aliquota-uniao` = `0.9`, `/aliquota-uf` = `0.1`, `/aliquota-municipio` = `0.0` para qualquer data de 2026; 404 para 2025 e para qualquer data a partir de 2027-01-01 |
| `ALIQUOTA_PADRAO` | `ALPA_ID` PK; `ALPA_VALOR` REAL NOT NULL; `ALPA_MUNI_CD` FK NULL; `ALPA_UF_CD` FK NULL; `ALPA_ALRE_ID` FK; `ALPA_FORMA_APLICACAO` TEXT CHECK IN ('SUBSTITUICAO','ACRESCIMO','DECRESCIMO'); vigência | Índices por `ALPA_ALRE_ID`, `ALPA_MUNI_CD`, `ALPA_UF_CD`, vigência |
| `ALIQUOTA_AD_VALOREM` | Recriada no afterMigrate (l.53-64): `AADV_ID` PK; **`AADV_VALOR` REAL NULL**; `AADV_TBTO_ID` FK; `AADV_INICIO_VIGENCIA`; `AADV_FIM_VIGENCIA`; `AADV_CLTR_ID` FK NULL | Para `AADV_TBTO_ID = 1` (IS) o valor é forçado a `NULL` (afterMigrate:87-90) |
| `ALIQUOTA_AD_REM` | Recriada no afterMigrate (l.21-33): `AARE_ID` PK; **`AARE_VALOR` REAL NULL**; `AARE_UNMD_ID` FK; `AARE_TBTO_ID` FK; vigência | Idem: IS com valor `NULL` (afterMigrate:82-85) |
| `ALIQUOTA_AD_VALOREM_PRODUTO` | `AAVP_ID`; `AAVP_NCM_CD` FK→NCM; `AAVP_AADV_ID` FK; vigência | Índices em `AAVP_NCM_CD`, `AAVP_AADV_ID`, vigência |
| `ALIQUOTA_AD_VALOREM_SERVICO` | `AAVS_ID`; `AAVS_NBS_CD` FK→NBS; `AAVS_AADV_ID` FK; vigência | |
| `ALIQUOTA_AD_REM_PRODUTO` | `AARP_ID`; `AARP_NCM_CD` FK; `AARP_AARE_ID` FK; vigência | |
| `EXCECAO_AD_VALOREM_PRODUTO` / `_SERVICO`, `EXCECAO_AD_REM_PRODUTO` | `EAVP_ID`/`EAVS_ID`/`EARP_ID` PK; `*_NCM_CD` ou `*_NBS_CD`; `*_AAVP_ID`/`*_AAVS_ID`/`*_AARP_ID` FK; vigência | [revisado] Só têm o índice de vigência (nenhum em `*_NCM_CD`/`*_NBS_CD` nem na FK). Existem também `ALIQUOTA_AD_REM_SERVICO` (`AARS_ID`, `AARS_NBS_CD` FK→NBS, `AARS_AARE_ID` FK→`ALIQUOTA_AD_REM`, vigência) e `EXCECAO_AD_REM_SERVICO` (`EARS_ID`, `EARS_NBS_CD`, `EARS_AARS_ID`, vigência), que o doc omitia; nenhuma consulta de dados abertos as lê |
| `REDUTOR_COMPRA_GOVERNAMENTAL` | `RCGO_ID` PK; `RCGO_VALOR` REAL NOT NULL; `RCGO_INICIO_VIGENCIA`; `RCGO_FIM_VIGENCIA` | V0019:33-ss; carga inicial `(1, 50.0, '2027-01-01', NULL)`; V0023 inclui o redutor 2026. **[revisado]** `V0053` apaga `RCGO_ID = 1` e deixa `RCGO_ID = 2` com fim `NULL`; em execução (V0059) `/redutores-compra-governamental` devolve só `[{"valor":0.0,"inicioVigencia":"2026-01-01"}]` |
| `TRANSFERENCIA_CBS_ENTE_GOV` | `TCEG_ID` PK; `TCEG_VALOR` REAL NOT NULL; início/fim | V0019:52-ss; carga `(1,10.0,'2029-01-01','2029-12-31')`, `(2,20.0,2030)`, `(3,30.0,2031)`, `(4,40.0,2032)` (pode ter sido ampliada). **[revisado]** Em execução (V0059) a tabela está assim: `0.0` de 2026-01-01 a 2028-12-31; `10.0` 2029; `20.0` 2030; `30.0` 2031; `40.0` 2032; `100.0` de 2033-01-01 sem fim |

### 3.4 Atores (V0045)

| Tabela | Colunas |
|---|---|
| `GRUPO_ATOR` | `GRAT_ID` PK; `GRAT_DESCRICAO`; `GRAT_INICIO_VIGENCIA`; `GRAT_FIM_VIGENCIA`; `GRAT_ORDEM` INTEGER NOT NULL |
| `ATOR` | `ATOR_ID` PK; `ATOR_DESCRICAO`; `ATOR_GRAT_ID` FK; vigência; `ATOR_ORDEM` INTEGER NOT NULL |
| `ATOR_CLASSIFICACAO` | `ATCL_ID` PK; `ATCL_CLTR_ID` FK; `ATCL_ATOR_ID` FK; `ATCL_IN_PAPEL` TEXT CHECK IN ('Fornecedor','Adquirente'); vigência |
| `ATOR_CLASSIFICACAO_FUNDAMENTACAO` | `ATCF_ID` PK; `ATCF_FDLG_ID`; `ATCF_ATCL_ID`; vigência (não lida por estas rotas) |

Índices (V0045): `IDX_ATOR_GRAT_ID`, `IDX_ATCL_ATOR_ID`, `IDX_ATCL_CLTR_ID`, `IDX_ATCF_*`, e os de vigência. [revisado] Os "de vigência" aqui são índices de **uma coluna** (`IDX_GRAT_INICIO_VIGENCIA`/`_FIM_VIGENCIA`, `IDX_ATOR_INICIO_VIGENCIA`/`_FIM_VIGENCIA`, `IDX_ATCL_INICIO_VIGENCIA`/`_FIM_VIGENCIA`, `IDX_ATCF_INICIO_VIGENCIA`/`_FIM_VIGENCIA`); não há índice composto `(início, fim)` para as tabelas de atores (o `afterMigrate` não lista nenhuma). `ATOR_CLASSIFICACAO_FUNDAMENTACAO.ATCF_FDLG_ID`/`ATCF_ATCL_ID` são FKs.

### 3.5 Versão da base

`VERSAO_BASE_DADO`: `VRBD_ID` INTEGER PK; `VRBD_DATA` TEXT NOT NULL (padrão do baseline `strftime('%Y-%m-%dT%H:%M:%f-0300','now','localtime')`, mas as migrações inserem `datetime('AAAA-MM-DD')`; [revisado] as sete primeiras linhas, do `B0001`, são só `AAAA-MM-DD`; o default nunca é usado); `VRBD_DESCRICAO` TEXT NOT NULL; `VRBD_VERSAO_BASE_DADO` TEXT. A consulta usa `findTopByOrderByIdDesc` (`J/domain/repository/VersaoBaseDadosRepository.java:19`).

### 3.6 Tabelas fora do escopo desta camada

`CLASSIF_NBS_INDOP_LC`, `INDICADOR_OPERACAO_IBS_CBS`, `LISTA_SERVICOS_LC_116` (NFS-e: `IndicadorOperacaoRepository`), `AJUSTE`, `REDUTOR`, `APROPRIACAO_CREDITO_ADQUIRENTE`, `TOMADOR_ESPECIFICO` (cálculo), e as tabelas do Simples Nacional criadas em V0049-V0051 (`ATIVIDADE_SIMPLES_NACIONAL`, `TIPO_RECEITA_BRUTA_SIMPLES_NACIONAL`, `TIPO_DFE_CALCULO_SIMPLES_NACIONAL`, `REGIME_APURACAO_SIMPLES_NACIONAL`, `TRANSICAO_ALIQUOTA_COMPRA_GOV_SIMPLES_NACIONAL`, `TIPO_DFE_ATIVIDADE_SIMPLES_NACIONAL`). Sem documentação aqui.

## 4. Matriz de rotas de dados abertos

Prefixo completo: `/api/calculadora/dados-abertos` (controlador `J/api/controller/DadosAbertosController.java:59-62`: `value = "calculadora/dados-abertos"`, `produces = APPLICATION_JSON_VALUE`). Todas as rotas são `GET`. Parâmetros `data` são `LocalDate` obrigatórios, exceto onde indicado. Sem `@Validated` no controlador (seção 8.5 sobre `@Pattern` nas interfaces).

Legenda de cabeçalhos:

- `CC1h`: `Cache-Control: max-age=3600, public` (gerado por `CacheControl.maxAge(Duration.ofHours(1)).cachePublic()`, `DadosAbertosController.java:392-394`; ordem das diretivas é a do Spring: `max-age` primeiro, `public` depois; [revisado] confirmado em execução: `max-age=3600, public`).
- `CC1h-manual`: `Cache-Control: public, max-age=3600` (literal, `DadosAbertosController.java:419,430`). **São duas grafias diferentes.** [revisado] Confirmado em execução: `public, max-age=3600` nas rotas 16 e 17.
- `WARN`: cabeçalho `x-warning-dados-simulados: 1` quando `data >= 2027-01-01` (`DadosAbertosService.java:746-754`, controlador `:403-410`, constante `:66`). [revisado] Confirmado em execução na rota 13 e na NCM tributada com data 2027. Nas rotas 24-26 (alíquotas) o cabeçalho **nunca aparece num 200 com o `.db` V0059**, porque a partir de 2027 elas respondem 404 (ver 7.11); em 404 não há `x-warning-dados-simulados`.
- Sem cabeçalho de cache explícito: a resposta recebe os cabeçalhos padrão do Spring Security (ver 8.7).

| # | Rota | Parâmetros | Cabeçalhos | Método do serviço | Linhas |
|---|---|---|---|---|---|
| 1 | `/ufs` | — | CC1h | `consultarUfs` | C:74-79; S:123-131 |
| 2 | `/ufs/municipios` | `siglaUf` | CC1h | `consultarMunicipiosPorSiglaUf` | C:82-88; S:134-142 |
| 3 | `/situacoes-tributarias/cbs-ibs` | `siglaDfe` (opcional), `data` | CC1h | `consultarCstsComClassificacoesCbsIbs` | C:91-97; S:603-612 |
| 4 | `/situacoes-tributarias/is` | `siglaDfe` (opcional), `data` | CC1h | `consultarCstsComClassificacoesIs` | C:306-312; S:614-624 |
| 5 | `/situacoes-tributarias/imposto-seletivo` | `data` | — | `consultarSituacoesTributarias(1, data)` | C:194-198; S:144-153 |
| 6 | `/classificacoes-tributarias/{idSituacaoTributaria}` (obsoleta) | path `Long`, `data` | — | `consultarClassificacoesTributariasPorIdSituacaoTributaria` | C:108-115; S:155-182 |
| 7 | `/classificacoes-tributarias/imposto-seletivo/{cst}` | `data` | — | `…PorCstETributoTipo(cst, ["IS"], data)` | C:118-125; S:184-209 |
| 8 | `/classificacoes-tributarias/cbs-ibs/{cst}` | `data` | — | `…PorCstETributoTipo(cst, ["CBS","IBSUF","IBSMun"], data)` | C:128-135; S:184-209 |
| 9 | `/classificacoes-tributarias/cbs-ibs/class-trib/{cClassTrib}` | `data` | — | `consultarClassificacaoTributariaCbsIbsPorCodigo` | C:138-145; S:406-444 |
| 10 | `/classificacoes-tributarias/is/class-trib/{cClassTrib}` | `data` | — | `consultarClassificacaoTributariaIsPorCodigo` | C:148-155; S:446-475 |
| 11 | `/classificacoes-tributarias/cbs-ibs` | `data` | — | `consultarClassificacoesTributariasCbsIbs` | C:158-163; S:340-373 |
| 12 | `/classificacoes-tributarias/cbs-ibs/por-atores` | `data`, `fornecedor` (Long, opc.), `adquirente` (Long, opc.), `siglaDfe` (opc.) | CC1h | `…CbsIbsPorAtores` | C:166-175; S:389-404 |
| 13 | `/classificacoes-tributarias/imposto-seletivo` | `data` | WARN | `consultarClassificacoesTributariasImpostoSeletivo` | C:178-183; S:477-499 |
| 14 | `/classificacoes-tributarias/nbs` | `nbs` (**[revisado] `@Pattern ^\d{9}$` da interface é aplicado: fora do padrão = 400 `Validation failure`, ver 8.5**), `data` | — | `listarClassificacaoAplicavelPorNbs` | C:186-191; S:733-744 |
| 15 | `/classificacoes-tributarias/cbs-ibs/{siglaDfe}/{cClassTrib}` | `data` | — | `consultarValidadeDfeClassificacaoTributaria` | C:299-303; S:565-601 |
| 16 | `/classificacoes-tributarias/nbs-aplicavel` | `cClassTrib`, `nbs`, `dataOcorrenciaFatoGerador` | CC1h-manual | `validarNbsAplicavel` | C:413-421; S:756-782 |
| 17 | `/classificacoes-tributarias/ncm-aplicavel` | `cClassTrib`, `ncm`, `dataOcorrenciaFatoGerador` | CC1h-manual | `validarNcmAplicavel` | C:424-432; S:784-811 |
| 18 | `/ncm` | `ncm`, `data` | WARN só se `tributadoPeloImpostoSeletivo` | `consultarNcm` | C:201-208; S:211-244 |
| 19 | `/ncm/vigentes` | `data` | CC1h | `consultarNcmsVigentes` | C:236-241; S:925-927 |
| 20 | `/nbs` | `nbs`, `data` | WARN só se `tributadoPeloImpostoSeletivo` | `consultarNbs` | C:244-251; S:258-287 |
| 21 | `/nbs/lista` | `data` | — | `listarNbs` | C:254-258; S:301-308 |
| 22 | `/nbs-aplicaveis` | `cClassTrib` (**[revisado] `@Pattern ^\d{6}$` aplicado: fora do padrão = 400 `Validation failure`, ver 8.5**), `data` | — | `listarNbsAplicaveisPorClassificacao` | C:261-265; S:708-731 |
| 23 | `/fundamentacoes-legais` | `data` | — | `consultarFundamentacoesLegais` | C:268-272; S:310-338 |
| 24 | `/aliquota-uniao` | `data` | WARN | `consultarAliquota(2, null, null, data)` | C:275-280; S:521-529 |
| 25 | `/aliquota-uf` | `codigoUf` (Long), `data` | WARN | `consultarAliquota(3, codigoUf, null, data)` | C:283-288 |
| 26 | `/aliquota-municipio` | `codigoMunicipio` (Long), `data` | WARN | `consultarAliquota(4, null, codigoMunicipio, data)` | C:291-296 |
| 27 | `/dfe/grupos` | `data` (**opcional**; sem ela usa `LocalDate.now()`) | CC1h | `consultarTiposDfeAgrupados` | C:315-321; S:822-859 |
| 28 | `/ator/grupos` | `data`, `papel` (opc., enum `FORNECEDOR`/`ADQUIRENTE`) | CC1h | `consultarAtoresAgrupados` | C:378-385; S:890-923 |
| 29 | `/nomenclatura/{siglaDfe}/{cClassTrib}` | `data` | CC1h | `consultarNomenclatura` | C:369-375; S:861-880 |
| 30 | `/redutores-compra-governamental` | — | CC1h | `consultarRedutoresCompraGovernamental` | C:345-350; S:671-680 |
| 31 | `/transferencias-cbs` | — | CC1h | `consultarTransferenciasCBS` | C:353-358; S:682-691 |
| 32 | `/transferencias-ibs` | — | CC1h | `consultarTransferenciasIBS` (constante em código) | C:361-366; S:693-706 |
| 33 | `/versao` | — | — | monta `VersaoOutput` | C:324-342 |

Fora de `dados-abertos` mas na escopo do pedido: `GET /api/calculadora/observabilidade/erros?codigo=` (seção 8.8) e `GET /api/versao/status` só no perfil `offline` (seção 10.2).

**Resolução de rotas com segmentos literais e variáveis** (Spring escolhe o padrão mais específico): em `/classificacoes-tributarias/…`, os literais `cbs-ibs`, `imposto-seletivo`, `nbs`, `nbs-aplicavel`, `ncm-aplicavel` têm precedência sobre `{idSituacaoTributaria}`; `/cbs-ibs/class-trib/{c}` e `/cbs-ibs/por-atores` têm precedência sobre `/cbs-ibs/{siglaDfe}/{cClassTrib}` e `/cbs-ibs/{cst}`. Uma `siglaDfe` chamada literalmente `class-trib` cairia na rota 9, não na 15.

## 5. Tipos, nulos e formato do JSON

### 5.1 Regras globais de serialização

- Jackson configurado em `application-offline.yml:44-52`: `write-dates-as-timestamps: false`, `fail-on-unknown-properties: false`, `property-naming-strategy: LOWER_CAMEL_CASE`, **`default-property-inclusion: NON_NULL`** (l.52). Todos os `*Output` também têm `@JsonInclude(NON_NULL)` e implementam `SerializationVisibility` (`J/api/model/SerializationVisibility.java:12`: `@JsonAutoDetect(fieldVisibility = ANY, getterVisibility = NONE, setterVisibility = NONE)`), isto é, **o nome JSON é o nome do campo Java e a ordem é a ordem de declaração dos campos** (a confirmar byte a byte pelo corpus).
- Campos `null` são omitidos (não aparece `"campo": null`). Campos `boolean` primitivos nunca são nulos: sempre aparecem (`false` por padrão).
- `LocalDate` sai como `"AAAA-MM-DD"`.
- `BigDecimal` sai pelo `toString()` do Jackson (sem `WRITE_BIGDECIMAL_AS_PLAIN`): por exemplo `60.0`, `0.9`, `8.4`. Notação científica só apareceria para escala negativa ou expoente muito pequeno (≤ -7); não ocorre com os dados atuais.
- Enum `FormaAplicacaoEnum` sai pelo nome (`"SUBSTITUICAO"`, `"ACRESCIMO"`, `"DECRESCIMO"`); não há `@JsonValue` (`J/domain/model/enumeration/FormaAplicacaoEnum.java`).
- Compressão gzip no servidor para JSON ≥ 1024 bytes (cabeçalho de requisição `Accept-Encoding`).

### 5.2 Como cada coluna vira número no Java

Há dois caminhos, com consequência diferente para o port:

1. **Entidades JPA/JPQL com `BigDecimal`** (alíquotas, redutores, transferências): `ALIQUOTA_REFERENCIA.ALRE_VALOR`, `ALIQUOTA_PADRAO.ALPA_VALOR`, `AADV_VALOR`, `AARE_VALOR`, `RCGO_VALOR`, `TCEG_VALOR` mapeiam para `java.math.BigDecimal`. O valor `REAL` do SQLite chega como `double`; a conversão para `BigDecimal` do sqlite-jdbc deve produzir o decimal mais curto que identifica o `double` (por exemplo `0.9`, `8.4`, `60.0`), mas isso **não foi verificado** (item 12.2). Regra de impressão para o port: representação decimal mais curta que faz ida e volta, **sempre com ao menos uma casa** (`50.0`, `0.0`, `100.0`), sem notação científica.
2. **Consultas nativas retornando `Object[]`** (percentuais de redução em `consultarTratamentoClassificacaoCbsIbs`): o serviço chama `convertToBigDecimal` (`DadosAbertosService.java:534-563`): `BigDecimal` fica; `Float` vira `BigDecimal.valueOf(((Float) v).doubleValue())`; `Double` vira `BigDecimal.valueOf(Double)`; `Integer`/`Long` viram `BigDecimal.valueOf`; `String` vira `new BigDecimal(s)` (falha vira `null`). Se o driver devolver `Float` para colunas `REAL`, valores não exatos em binário apareceriam como `0.10000000149011612`. **Hoje isso não aparece** porque todos os `PERE_VALOR` existentes são inteiros (0, 30, 40, 50, 60, 70, 80, 100; medido no baseline e confirmado pelos `INSERT`/`UPDATE` de V0006…V0056 que mencionam `PERE_VALOR`). Qualquer percentual futuro não inteiro exige conferência (item 12.2).

Regras de nulo por campo: `percentualReducaoCbs/IbsUf/IbsMun` ficam `null` (omitidos) quando não há linha de `PERCENTUAL_REDUCAO` vigente para o tributo 2, 3 ou 4 (os três `LEFT JOIN`). Aliquotas ad valorem/ad rem do IS são `null` por construção (afterMigrate), embora o DTO exista.

### 5.3 Arredondamento e escala

Esta camada **não arredonda** nada (nenhum `RoundingMode`, `setScale`, `round`). A única aritmética é a do `AliquotaResultadoDTO` (seção 7.12): `BigDecimal.add` e `BigDecimal.subtract` exatas, com a escala do resultado igual à maior das escalas (regra do `BigDecimal`). O port deve usar decimal exato nessa soma, **nunca `f64`** (`0.1 + 0.2` em `f64` vale `0.30000000000000004`, em `BigDecimal` vale `0.3`).

## 6. Os 33 formatos de resposta

Notação: campos na ordem de declaração. "(omitido se nulo)" = `Integer`/`String`/`BigDecimal`/`LocalDate` objeto. Booleanos primitivos sempre presentes.

| Saída | Arquivo (`J/api/model/output/dadosabertos/`) | Campos, em ordem |
|---|---|---|
| UF | `UfDadosAbertosOutput` | `sigla`, `nome`, `codigo` (Long) |
| Município | `MunicipioDadosAbertosOutput` | `codigo` (Long), `nome` |
| Situação tributária | `SituacaoTributariaDadosAbertosOutput` | `id`, `codigo`, `descricao` |
| Situação com classificações | `SituacaoClassificacaoAninhadoOutput` | `id`, `codigo`, `descricao`, `classificacoesTributarias[]` = `{codigo, descricao}` (`ClassificacaoTributariaOutput`) |
| Classificação tributária | `ClassificacaoTributariaDadosAbertosOutput` | `codigo`, `descricao`, `tipoAliquota`, `nomenclatura`, `descricaoTratamentoTributario`, `incompativelComSuspensao`, `exigeGrupoDesoneracao`, `possuiPercentualReducao`, `indicaApropriacaoCreditoAdquirenteCbs`, `indicaApropriacaoCreditoAdquirenteIbs`, `indicaCreditoPresumidoFornecedor`, `indicaCreditoPresumidoAdquirente` (todos boolean), `creditoOperacaoAntecedente`, `percentualReducaoCbs`, `percentualReducaoIbsUf`, `percentualReducaoIbsMun`, `tipoReceitaBrutaSimplesNacional` (Integer), `tiposDfeClassificacao[]` = `{tipo (Integer), sigla, descricao}`, `dataAtualizacao` |
| Fundamentação | `FundamentacaoClassificacaoDadosAbertosOutput` | `codigoClassificacaoTributaria`, `descricaoClassificacaoTributaria`, `codigoSituacaoTributaria`, `descricaoSituacaoTributaria`, `conjuntoTributo`, `texto`, `textoCurto`, `referenciaNormativa` |
| NCM | `NcmDadosAbertosOutput` | `tributadoPeloImpostoSeletivo`, `temAliquotaAdValorem`, `temAliquotaAdRem` (boolean), `aliquotaAdValorem`, `aliquotaAdRem` (BigDecimal), `capitulo`, `posicao`, `subposicao`, `item`, `subitem`, `unidade` |
| NBS | `NbsDadosAbertosOutput` | `tributadoPeloImpostoSeletivo`, `temAliquotaAdValorem` (boolean), `aliquotaAdValorem`, `capitulo`, `posicao`, `subposicao1`, `subposicao2`, `item` |
| NBS (lista) | `NbsListaDadosAbertosOutput` | `codigo`, `descricao` |
| NCM vigente | `NcmVigenciaOutput` (record) | `ncm`, `descricao` |
| Validação NBS | `NbsAplicavelOutput` | `cClassTrib`, `nbs`, `dataOcorrenciaFatoGerador` (texto `AAAA-MM-DD`), `valido` |
| Validação NCM | `NcmAplicavelOutput` | `cClassTrib`, `ncm`, `dataOcorrenciaFatoGerador`, `valido` |
| Alíquota | `AliquotaDadosAbertosOutput` | `aliquotaReferencia`, `aliquotaPropria`, `formaAplicacao` |
| Validade DF-e | `ValidadeDfeClassificacaoTributariaDadosAbertosOutput` | `siglaDfeInformado`, `validoParaSiglaDfeInformado`, `nomenclatura`, `exigeGrupoTributacaoRegular`, `permiteDiferimento`, `possibilidadeCreditoPresumido`, `exigeGrupoIbsCbs` |
| Grupo DF-e | `GrupoDfeDadosAbertosOutput` | `id` (**String**), `titulo`, `ordem`, `tipos[]` = `{codigo, titulo, descricao, modelo, ordem}` (`TipoDfeDadosAbertosOutput`; `descricao` nunca preenchido, logo omitido) |
| Grupo de ator | `GrupoAtorDadosAbertosOutput` | `id` (Long), `descricao`, `ordem`, `atores[]` = `{id, descricao, ordem}` |
| Nomenclatura | `NomenclaturaDadosAbertosOutput` | `siglaDfe`, `cClassTrib`, `data` (LocalDate), `nomenclatura`, `obrigatorio`, `ncmOpcional`, `nbsOpcional` (Boolean objeto, nunca nulo aqui) |
| Redutor compra gov. | `RedutorCompraGovernamentalDadosAbertosOutput` | `valor`, `inicioVigencia`, `fimVigencia` (omitido se nulo) |
| Transferência CBS / IBS | `TransferenciaCBSDadosAbertosOutput`, `TransferenciaIBSDadosAbertosOutput` | `valor`, `inicioVigencia`, `fimVigencia` (omitido se nulo) |
| Versão | `VersaoOutput` | `versaoApp`, `descricaoVersaoApp`, `versaoDb`, `descricaoVersaoDb`, `dataVersaoDb`, `ambiente` |
| Erro catalogado | `J/api/exceptionhandler/dto/ErroDescricao.java` (record) | `codigo`, `titulo`, `descricao` |

(Não são 33 formatos distintos; o título refere-se às 33 rotas da seção 4. Há ~21 formatos únicos acima.)

## 7. Consultas por rota (SQL, pós-processamento, JSON)

SQL exato do Java está no **apêndice A** (blocos literais `@Query`/`@NativeQuery`). Aqui: qual consulta cada rota usa, o que o serviço faz com as linhas e as particularidades. "SQL derivado" = tradução do JPQL feita nesta análise; vale como especificação, mas a forma que o Hibernate gera pode diferir em detalhes (ordem do `FROM`, aliases).

### 7.1 `/ufs` e `/ufs/municipios`

- `/ufs`: `ufService.consultarTodos()` = `UfRepository.findAll()` (`J/domain/service/UfService.java:33-35`). SQL derivado: `SELECT UF_CD, UF_NOME, UF_SIGLA FROM UF`. **Sem `ORDER BY`**: a ordem é a do `rowid` (`UF_CD` é `INTEGER PRIMARY KEY`, logo ordem crescente de código). Saída: `{sigla, nome, codigo}`.
- `/ufs/municipios?siglaUf=`: `MunicipioRepository.consultarTodosPorSiglaUf` (`MunicipioRepository.java:31-33`). SQL derivado: `SELECT m.MUNI_CD, m.MUNI_UF_CD, m.MUNI_NOME FROM MUNICIPIO m JOIN UF u ON u.UF_CD = m.MUNI_UF_CD WHERE LOWER(u.UF_SIGLA) = LOWER(?)`. A comparação é sem diferenciar maiúsculas (`rs`, `RS`). **Sem `ORDER BY`**; o plano mais provável (índice `idx_municipio_uf_cd`) devolve em ordem crescente de `MUNI_CD`. UF desconhecida: **lista vazia, HTTP 200** (nenhuma exceção). Saída: `{codigo, nome}`. `siglaUf` ausente: 400 (seção 8.4).

### 7.2 `/situacoes-tributarias/imposto-seletivo` (rota 5)

`SituacaoTributariaRepository.consultarPorIdTributo(1, data)` (`SituacaoTributariaRepository.java:25-34`). SQL derivado:

```sql
SELECT s.* FROM TRIBUTO_SITUACAO_TRIBUTARIA t
JOIN SITUACAO_TRIBUTARIA s ON s.SITR_ID = t.TRST_SITR_ID
WHERE t.TRST_TBTO_ID = 1
  AND t.TRST_INICIO_VIGENCIA <= ?data
  AND (t.TRST_FIM_VIGENCIA IS NULL OR t.TRST_FIM_VIGENCIA >= ?data)
```

A vigência da própria situação **não** é testada. Sem `ORDER BY`. Saída: `{id, codigo, descricao}` por linha (sem deduplicar).

### 7.3 `/situacoes-tributarias/cbs-ibs` e `/situacoes-tributarias/is` (rotas 3 e 4)

- Rota 3: `siglaDfe` nulo ou em branco (`isBlank`) → `buscarCstsComClassificacoesCbsIbsTodosDfes(data)`; senão normaliza com `SiglasDFeEnum.getPorSiglaNormalizada(siglaDfe).getChaveNormalizada()` e chama `buscarCstsComClassificacoesCbsIbs(sigla, data)` (`DadosAbertosService.java:603-612`). Sigla inválida: `SiglaDFeNaoEncontradaException` → **422** (teste `Teste_dadosabertos_11…:68-73`).
- Rota 4: se `siglaDfe` informada e não em branco, valida/normaliza (inválida → 422); se a sigla não for `NFE` ou `NFCE` (`impostoSeletivoAplicavel`), responde `[]`; senão chama `buscarCstsComClassificacoesIs(data)` (`DadosAbertosService.java:614-624`). A consulta do IS **não filtra por DF-e** (há um `TODO` no código).
- SQL: apêndice A, `TipoDfeClassificacaoRepository.buscarCstsComClassificacoesCbsIbs / …TodosDfes / …Is`. Todas têm `SELECT DISTINCT` e `ORDER BY st.SITR_CD ASC, ct.CLTR_CD ASC` (ordenação por texto, binária). Observação: as variantes "todos os DF-es" e "IS" **não usam** `TIPO_DFE_CLASSIFICACAO` nem testam a vigência de `ct`/`st`; só a vigência de `tst` (`TRIBUTO_SITUACAO_TRIBUTARIA`) com `TRST_TBTO_ID != 1` (CBS/IBS) ou `= 1` (IS). A variante com DF-e sim usa `TIPO_DFE_CLASSIFICACAO` e `TIPO_DFE`.
- Pós-processamento (`agruparCstsComClassificacoes`, `DadosAbertosService.java:626-654`): agrupa linhas por `codigoCst` em um `LinkedHashMap` (preserva a ordem de primeira aparição); `id` e `descricao` vêm da primeira linha do grupo; cada linha acrescenta `{codigo, descricao}` em `classificacoesTributarias`.
- Comparação de sigla no SQL: `UPPER(REPLACE(REPLACE(REPLACE(td.TPDF_SIGLA,' ',''),'-',''),'_','')) = :siglaDfe` (a sigla do banco é normalizada no SQL e a do parâmetro em Java).
- Data anterior ao início de qualquer vigência: lista vazia (200). Teste: `Teste_dadosabertos_11…:88-95`.

### 7.4 Classificações por CST e por id de situação (rotas 6, 7, 8)

- Rota 6 (obsoleta, `@Deprecated(since="2026-01-13", forRemoval=true)`, `DadosAbertosController.java:108-115`): `consultarTratamentoClassificacaoPorIdSituacaoTributaria(id, data)` (SQL nativo, `TratamentoClassificacaoRepository.java:42-64`). Colunas por posição: `[0] CLTR_CD`, `[1] CLTR_DESCRICAO`, `[2] CLTR_TIPO_ALIQUOTA`, `[3] CLTR_NOMENCLATURA`, `[4] TRTR_DESCRICAO`, `[5] TRTR_IN_INCOMPATIVEL_COM_SUSPENSAO`, `[6] TRTR_IN_EXIGE_GRUPO_DESONERACAO`, `[7] SITR_IND_GRED`, `[8] CLTR_ID`, `[9] CLTR_DATA_ATUALIZACAO`. `ORDER BY ct.CLTR_CD`.
- Rotas 7 e 8: `consultarTratamentoClassificacaoPorCstETributoTipo(cst, siglas, data)` (mesmo número e ordem de colunas; `TratamentoClassificacaoRepository.java:175-205`): `WHERE st.SITR_CD = :cst`, com `EXISTS` em `TRIBUTO_SITUACAO_TRIBUTARIA`/`TRIBUTO` para as siglas (`IS`; ou `CBS`,`IBSUF`,`IBSMun`) vigentes na data; mais vigência de `tc`, `ct`, `tt`, `st`. A lista de siglas é parametrizada como `IN (:tbtoSiglas)`.
- Mapeamento para o JSON (`DadosAbertosService.java:155-209`): `codigo`=[0]; `descricao`=[1]; `tipoAliquota`=[2]; `nomenclatura`=[3]; `descricaoTratamentoTributario`=[4]; `incompativelComSuspensao` = `[5] != null && [5] != 0`; `exigeGrupoDesoneracao` = idem [6]; **`possuiPercentualReducao` = idem [7], isto é, vem de `SITR_IND_GRED`, não de `TRTR_IN_POSSUI_PERCENTUAL_REDUCAO`**; `tiposDfeClassificacao` = lista de `TipoDfeClassificacao` vigentes (seção 7.5) para `CLTR_ID` = [8]; `dataAtualizacao` = `parseToLocalDate([9])`.
- Os quatro `indicaApropriacao…/indicaCreditoPresumido…` (boolean primitivo) **não são preenchidos** nessas rotas e saem como `false`; `creditoOperacaoAntecedente`, percentuais e `tipoReceitaBrutaSimplesNacional` saem omitidos.
- Sem deduplicação: se um `CLTR_ID` tiver mais de um `TRATAMENTO_CLASSIFICACAO` vigente, aparece mais de uma vez.
- A rota 6 não valida a existência do id: id inexistente → `[]` (200).
- Cast `(Integer)` em `[5]`, `[6]`, `[7]`: o driver precisa devolver `Integer` para `INTEGER` (os testes passam, então devolve).

### 7.5 `tiposDfeClassificacao` (usado em quase todas as classificações)

`obterListaDfeClassificacaoTributaria(idClassificacao, data)` (`DadosAbertosService.java:656-669`) chama `TipoDfeClassificacaoService.buscar` → `TipoDfeClassificacaoRepository.buscar` (JPQL `FROM TipoDfeClassificacao WHERE classificacaoTributaria.id = :id AND inicioVigencia <= :data AND (fimVigencia IS NULL OR fimVigencia >= :data)`; `TipoDfeClassificacaoRepository.java:25-31`). SQL derivado: `SELECT * FROM TIPO_DFE_CLASSIFICACAO WHERE TDCL_CLTR_ID = ? AND TDCL_INICIO_VIGENCIA <= ? AND (TDCL_FIM_VIGENCIA IS NULL OR TDCL_FIM_VIGENCIA >= ?)` e, para cada linha, o `TIPO_DFE` (`@ManyToOne`, carregado junto). **Sem `ORDER BY`.** Cada item vira `{tipo: TPDF_TIPO, sigla: TPDF_SIGLA (como gravada, por exemplo `NF-e`/`NFe`), descricao: TPDF_DESCRICAO}`. `tipo` é `Integer` e pode ser `null` (omitido). [revisado] **No `.db` final nenhuma das 18 linhas de `TIPO_DFE` tem `TPDF_TIPO` nulo** (`NF-e ABI` = 77, não nulo; o comentário de `TipoDfeRepository.java` também diz que o campo é preenchido em todos os registros); o ramo "omitir" existe no código mas não ocorre com esta base. Grafias de `TPDF_SIGLA` gravadas: `NF-e ABI`, `NF-e`, `NFC-e`, `CT-e`, `CT-e OS`, `BP-e`, `BP-e TA`, `BP-e TM`, `NF3-e`, `NFS-e`, `NFS-e Via`, `NFCom`, `DERE`, `NFAg`, `NFGas`, `CT-e Simplificado`, `DIR`, `Duimp`. **Ordem observada no Java real, igual à do `.db` regenerado**: para a classificação `000001` em 2026-06-01 os `tipo` saem `55,65,57,67,63,83,66,91,62,75,76,95,96` (ordem do índice `idx_tipo_dfe_classificacao_vigencia`, por início de vigência e depois `rowid`; não há índice em `TDCL_CLTR_ID`), e para `200003`: `55,65,96`.

### 7.6 Classificação única CBS/IBS e IS (rotas 9 e 10)

- Rota 9: `consultarTratamentoClassificacaoCbsIbs(cClassTrib, data)` (`TratamentoClassificacaoRepository.java:67-113`). Colunas: `[0] CLTR_ID`, `[1] CLTR_CD`, `[2] CLTR_DESCRICAO`, `[3] CLTR_TIPO_ALIQUOTA`, `[4] CLTR_NOMENCLATURA`, `[5] TRTR_DESCRICAO`, `[6] TRTR_IN_INCOMPATIVEL_COM_SUSPENSAO`, `[7] TRTR_IN_EXIGE_GRUPO_DESONERACAO`, `[8] SITR_IND_GRED`, `[9] CLTR_IN_APROPRIACAO_CREDITOS_ADQUIRENTES_CBS`, `[10] …_IBS`, `[11] CLTR_IN_CREDITO_PRESUMIDO_FORNECEDOR`, `[12] …_ADQUIRENTE`, `[13] CLTR_CREDITO_OPERACAO_ANTECEDENTE`, `[14] PERCENTUAL_REDUCAO_CBS`, `[15] PERCENTUAL_REDUCAO_IBSUF`, `[16] PERCENTUAL_REDUCAO_IBSMUN`, `[17] SITR_IND_GDIF`, `[18] CLTR_DATA_ATUALIZACAO`, `[19] CLTR_TPRBSN`. O SQL usa `tst.TRST_TBTO_ID == 2` (operador `==` do SQLite) e três `LEFT JOIN` em `PERCENTUAL_REDUCAO` (tributos 2, 3, 4) com filtro de vigência no `ON`.
- A rota 9 usa a **primeira linha** (`resultado.get(0)`, `DadosAbertosService.java:416`); lista vazia → `ClassificacaoTributariaNaoEncontradaException(cClassTrib, "CBS e IBS", data)` → **404**, mensagem `Classificação tributária não encontrada para código %s e data %s (%s)` (`J/domain/service/exception/ClassificacaoTributariaNaoEncontradaException.java`), por exemplo `…para código 999999 e data 2027-01-01 (CBS e IBS)`. Nenhuma validação de formato do código (`@Pattern` só existe em interface; seção 8.5).
- Mapeamento (`DadosAbertosService.java:422-443`): os campos `indica*` usam `[9..12] != null && != 0`; `creditoOperacaoAntecedente`=[13]; `percentualReducaoCbs/IbsUf/IbsMun` = `convertToBigDecimal([14..16])` (nulo se o `LEFT JOIN` não achou); `possuiPercentualReducao` = `[8] != 0` (de `SITR_IND_GRED`); **`tipoReceitaBrutaSimplesNacional` = `row[19] != null ? ((Number) row[19]).intValue() : null`** (`DadosAbertosService.java:440`; só esta rota; `[19]` é `CLTR_TPRBSN`, NOT NULL, então sempre presente; [revisado] o texto anterior omitia o teste de nulo); `dataAtualizacao` = `parseToLocalDate(row, 18)`. `[17]` (`SITR_IND_GDIF`) não é usado.
- Rota 11 (lista, `consultarClassificacoesTributariasCbsIbs`, `DadosAbertosService.java:340-373`): mesma consulta com `codigo = null`; mesmo mapeamento **sem** `tipoReceitaBrutaSimplesNacional` (omitido). `ORDER BY ct.CLTR_CD`.
- Rota 10 e rota 13 (IS): `consultarTratamentoClassificacaoImpostoSeletivo(codigo|null, data)` (`TratamentoClassificacaoRepository.java:143-170`; `TRST_TBTO_ID == 1`). Colunas `[0] CLTR_ID`… `[8] SITR_IND_GRED`, `[9] TRTR_IN_POSSUI_PERCENTUAL_REDUCAO`, `[10] SITR_IND_GDIF`, `[11] CLTR_DATA_ATUALIZACAO`. O serviço lê a data em **`[10]`** (`DadosAbertosService.java:473,495`), que é `SITR_IND_GDIF` (0/1): `parseToLocalDate` tenta `LocalDate.parse("0")`, lança, captura (`DadosAbertosService.java:516-518`) e devolve `null`. **Resultado: `dataAtualizacao` nunca aparece para o Imposto Seletivo.** Além disso, no banco `CLTR_DATA_ATUALIZACAO` é `NULL` para o IS (`V0026:43`). O port deve omitir o campo (e, se um dia o dado existir, o comportamento do Java continuaria omitindo). Rota 10 não encontra → 404 com tributo `"IS"` (`DadosAbertosService.java:451-453`).
- Rota 13 devolve `WARN` (`DadosAbertosController.java:181-182`).

### 7.7 Classificações por atores (rota 12)

Fluxo (`DadosAbertosService.java:389-404`): obtém `consultarClassificacoesTributariasCbsIbs(data)` (rota 11); se `fornecedor`, `adquirente` e `siglaDfe` são todos nulos, devolve a lista inteira. Caso contrário normaliza `siglaDfe` com `SiglasDFeEnum.normalizarSigla` (**apenas** normaliza: maiúsculas, remove espaço/hífen/sublinhado; **não** valida, então sigla desconhecida resulta em filtro que zera a lista, sem 422) e executa `ClassificacaoTributariaRepository.listarCodigosClassificacoesPorAtores(data, fornecedor, adquirente, siglaNormalizada)` (`ClassificacaoTributariaRepository.java:98-133`). Mantém só as classificações da lista da rota 11 cujo `codigo` esteja no conjunto devolvido. Regra do SQL: classificação **sem** nenhum vínculo vigente em `ATOR_CLASSIFICACAO` no papel consultado é aplicável a qualquer ator naquele papel; fornecedor e adquirente informados juntos compõem um E. A ordem final é a da rota 11 (`CLTR_CD`).

### 7.8 NCM (rotas 18 e 19)

`consultarNcm` (`DadosAbertosService.java:211-244`):

1. `validarNcm`: `null` → `jakarta.validation.ValidationException("O campo NCM é obrigatório.")`; não só dígitos (`!ncm.matches("\\d+")`) → `ValidationException("O campo NCM deve conter somente dígitos.")`. **Essa exceção não é `ValidacaoException` do projeto e não tem handler próprio; cai no `@ExceptionHandler(Exception.class)` e vira HTTP 500** com título "Erro de sistema não previsto" (a confirmar; seção 8.3). Não há exigência de 8 dígitos (a regra está comentada, `:253-255`). [revisado] Confirmado em execução: `ncm=abc` e `ncm=` (vazio) respondem **HTTP 500**, `type` `…/errors/erro-de-sistema-nao-previsto`, `title` `Erro de sistema não previsto`, `detail` `O campo NCM deve conter somente dígitos.` (o vazio não é `null`, cai no `matches`). `ncm=24` (capítulo) responde 200. `ncm` ausente (sem o parâmetro) é 400 do Spring.
2. `ncmRepository.existeNcm(ncm, data)`: `SELECT EXISTS(SELECT 1 FROM NCM n WHERE n.NCM_CD = :codigo AND :data BETWEEN n.NCM_INICIO_VIGENCIA AND COALESCE(n.NCM_FIM_VIGENCIA, :data))` (`NcmRepository.java:42-49`). Não existe → `NcmNaoEncontradaException(ncm, data)` → **404**, detalhe `NCM de código %s não encontrada para a data %s` (ex.: `NCM de código 24020009 não encontrada para a data 2027-01-01`, assertado em `Teste_dadosabertos_6…`). Observe que o código precisa existir como **linha da tabela `NCM`**, e a tabela tem códigos de 2 a 8 dígitos; um capítulo (`24`) é um "NCM válido" aqui.
3. IS: `aliquotaAdValoremProdutoService.buscarAliquotaAdValorem(ncm, 1L, data)` e `aliquotaAdRemProdutoService.buscarAliquotaAdRem(ncm, 1L, data)` (consultas JPQL do apêndice A; ver 7.14). `tributadoPeloImpostoSeletivo = temAdValorem || temAdRem`, onde "tem" = o DTO não é nulo (mesmo que o valor seja `NULL`).
4. Descrições: `buscarDescricaoNcm(ncm, n, data)` com `n` = 2, 4, 6, 7, 8 para `capitulo`, `posicao`, `subposicao`, `item`, `subitem` (`:236-240`). SQL: `SELECT LTRIM(RTRIM(n.NCM_DESCRICAO,' '),' -') FROM NCM n WHERE n.NCM_CD = SUBSTR(:codigo,1,:limite) AND :data BETWEEN … `. **`RTRIM` remove só espaços à direita; `LTRIM` remove espaços e hífens à esquerda** (conjunto `' -'`). Ex.: `'- Charutos e cigarrilhas…'` → `'Charutos e cigarrilhas…'`. Cada nível ausente vira `null` (omitido). [revisado] Em execução: `ncm=24022000` não tem linha de 6 nem de 7 dígitos, então a resposta traz só `capitulo`, `posicao`, `subitem` e `unidade` (`VN`). **Com o `.db` V0059 `aliquotaAdValorem` e `aliquotaAdRem` nunca aparecem no JSON** (valor `NULL` do IS por causa do `afterMigrate`); só `tributadoPeloImpostoSeletivo`, `temAliquotaAdValorem` e `temAliquotaAdRem` indicam a incidência (`24022000` e `22030000` em 2027: `true`; mesmas NCMs em 2026-06-01: `false`/`false`/`false`).
5. `unidade` = sigla da unidade de medida do ad rem (`aliquotaAdRem.unidadeMedida()`), `null` se não houver ad rem.
6. Rota 19 (`/ncm/vigentes`): `NcmRepository.buscarTodosNcmsVigentes` (`NcmRepository.java:76-85`): `SELECT DISTINCT n.NCM_CD, n.NCM_DESCRICAO FROM NCM n WHERE :data BETWEEN … AND LENGTH(n.NCM_CD) = 8 ORDER BY n.NCM_CD`; saída `[{ncm, descricao}]` com a descrição **crua** (sem `LTRIM/RTRIM`). Lista vazia é 200 (`Teste…ControllerIT:…1900-01-01`).

### 7.9 NBS (rotas 20, 21, 22) e classificações por NBS (rota 14)

- Rota 20 `consultarNbs` (`DadosAbertosService.java:258-287`): `validarNbs` como no NCM (mensagem `O campo NBS é obrigatório.` / `O campo NBS deve conter somente dígitos.`; mesma observação de HTTP 500); `nbsRepository.existeNbs` (`NbsRepository.java:40-47`); inexistente → `NbsNaoEncontradaException` → **404**, `NBS de código %s não encontrada para a data %s`. Alíquota ad valorem do IS via `AliquotaAdValoremServicoService.buscarAliquotaAdValoremDto(nbs, 1L, null, data)`; `tributadoPeloImpostoSeletivo = temAdValorem` (NBS não tem ad rem). Descrições por prefixo de tamanho 5, 6, 7, 8, 9 (`capitulo`, `posicao`, `subposicao1`, `subposicao2`, `item`) com a mesma trim `LTRIM(RTRIM(x,' '),' -')`.
- Rota 21 `listarNbs(data)`: `SELECT n FROM Nbs n WHERE :data BETWEEN … AND LENGTH(n.codigo) = 9 ORDER BY n.codigo` (`NbsRepository.java:53-60`); descrição crua.
- Rota 22 `listarNbsAplicaveisPorClassificacao` (`DadosAbertosService.java:708-731`): resolve a classificação CBS/IBS com `buscarClassificacaoTributariaCbsIbs(cClassTrib, data)` (SQL nativo, `ClassificacaoTributariaRepository.java:32-44`; inexistente → 404); se `classificacao.nomenclatura()` **não contém** `"NBS"` → `[]`; **atenção: `nomenclatura` pode ser `NULL` na coluna, e `.contains` em `null` lança `NullPointerException` → 500 (a confirmar: [revisado] não reproduzível com o `.db` V0059 — nas 161 classificações CBS/IBS de 2027-06-01 nenhuma tem `nomenclatura` nula; os valores são `NBS ou NCM` 61, `NCM` 74, `NBS` 24, `Não possui` 2, e as duas `Não possui` (`810001`, `820005`) respondem `[]` com 200)**. [revisado] O `@Pattern ^\d{6}$` da interface é aplicado (ver 8.5): `cClassTrib=abc` responde 400 antes de chegar ao serviço. `cClassTrib=999999` responde 404 `Classificação tributária não encontrada … (CBS e IBS)`; `000001` e `200001` (ambas `NBS ou NCM` sem vínculo) devolvem a lista inteira de 920 NBS, igual a `/nbs/lista`. Se não existe nenhuma linha em `NBS_APLICAVEL` para a classificação (`existeVinculoParaClassificacao == 1` mede existência sem filtro de vigência) → devolve `listarNbs(data)` inteiro; senão `listarNbsAplicaveisPorClassificacao(id, data)` (`NbsAplicavelRepository.java:101-115`, `DISTINCT … ORDER BY nbs.NBS_CD`, só NBS de 9 dígitos, excluindo as com exceção vigente). Saída `{codigo, descricao}` (descrição crua).
- Rota 14 `listarClassificacaoAplicavelPorNbs` (`DadosAbertosService.java:733-744`): `existeNbs` (404 se não existe, sem validar dígitos nem tamanho) → `listarCodigosClassificacoesVinculadasPorNbs(nbs, data)` (`NbsAplicavelRepository.java:121-131`, **sem `ORDER BY`**, sem `DISTINCT`; [revisado] o `@Pattern ^\d{9}$` da interface é aplicado, então `nbs` fora de 9 dígitos numéricos responde 400 `Validation failure` antes do `existeNbs`; em execução `115069000` devolve 78 códigos sem repetição e `999999999` devolve 404) seguido de `listarCodigosClassificacoesServicoSemVinculoNbs(data)` (`ClassificacaoTributariaRepository.java:70-80`, sem `ORDER BY`). Saída: **lista de strings** (`["200001", …]`), concatenação das duas, **sem deduplicar nem ordenar**.

### 7.10 Fundamentações legais (rota 23)

`FundamentacaoClassificacaoService.buscarTodas(data)` → `FundamentacaoClassificacaoRepository.buscarTodas` (`FundamentacaoClassificacaoRepository.java:43-49`): vigência só em `FUNDAMENTACAO_CLASSIFICACAO`, `ORDER BY fc.classificacaoTributaria.codigo` (empates sem ordem definida). Para cada linha (`DadosAbertosService.java:311-337`): carrega a classificação, sua situação e a fundamentação legal (todas `@ManyToOne` com carga imediata, sem teste de vigência); descobre o tributo com `TributoSituacaoTributariaRepository.consultarPorIdSituacaoTributaria` (`SELECT t.TRST_TBTO_ID … WHERE t.TRST_SITR_ID = :id AND :data BETWEEN … LIMIT 1`, **sem `ORDER BY`**; `TributoSituacaoTributariaRepository.java:23-30`); se o tributo for 1 (IS), a linha é descartada (`null` filtrado depois); `conjuntoTributo` é sempre `"CBS e IBS"` na prática (o ramo "Imposto Seletivo" é inalcançável: `idTributo == 1` já retornou antes). Se não houver tributo vigente: `TributoSituacaoTributariaNaoEncontradoException` (404; a mensagem tem erro de formatação `"s%"` e `String.format` pode lançar exceção de formato, a confirmar; seção 12.5). Campos: `codigoClassificacaoTributaria`, `descricaoClassificacaoTributaria`, `codigoSituacaoTributaria`, `descricaoSituacaoTributaria`, `conjuntoTributo`, `texto`, `textoCurto`, `referenciaNormativa`. A lista pode ser grande (uma linha por vínculo).

### 7.11 Aliquotas União, UF, município (rotas 24, 25, 26)

`consultarAliquota(idTributo, codigoUf, codigoMunicipio, data)` (`DadosAbertosService.java:521-529`) → `AliquotaPadraoService.buscarAliquota` → `AliquotaPadraoRepository.buscarAliquota` (`AliquotaPadraoRepository.java:25-47`). Tributos: União=2 (CBS), UF=3 (IBS UF), município=4 (IBS município). SQL derivado:

```sql
SELECT r.ALRE_VALOR, p.ALPA_VALOR, p.ALPA_FORMA_APLICACAO
FROM ALIQUOTA_REFERENCIA r
LEFT JOIN ALIQUOTA_PADRAO p
  ON p.ALPA_ALRE_ID = r.ALRE_ID
 AND ((?mun IS NULL AND p.ALPA_MUNI_CD IS NULL) OR (?mun IS NOT NULL AND p.ALPA_MUNI_CD = ?mun))
 AND ((?uf  IS NULL AND p.ALPA_UF_CD  IS NULL) OR (?uf  IS NOT NULL AND p.ALPA_UF_CD  = ?uf))
 AND p.ALPA_INICIO_VIGENCIA <= ?data
 AND (p.ALPA_FIM_VIGENCIA IS NULL OR p.ALPA_FIM_VIGENCIA >= ?data)
WHERE r.ALRE_TBTO_ID = ?tributo
  AND r.ALRE_INICIO_VIGENCIA <= ?data
  AND (r.ALRE_FIM_VIGENCIA IS NULL OR r.ALRE_FIM_VIGENCIA >= ?data)
```

- Nenhuma linha (por exemplo data antes do início da lei) → `AliquotaNaoEncontradaException(idTributo, codigoUf, municipio, data)` → **404**, mensagem `Alíquota de referencia ou padrão não encontrada para o tributo com id %s, UF %s, município %s e data %s` (grafia "referencia" sem acento, literal do código). Teste: `DadosAbertosControllerTest:176-198`.
- Mais de uma linha: erro de resultado não único do Spring Data → exceção genérica → HTTP 500 (a confirmar; não tratado em `AliquotaPadraoService`).
- O DTO `AliquotaResultadoDTO` (`J/domain/model/dto/AliquotaResultadoDTO.java`, construtor compacto) é construído pela própria consulta e **resolve a forma de aplicação**:
  - `valorReferencia == null` → `AliquotaReferenciaNaoEncontradaException`; negativo → `AliquotaNegativaException("referencia")`.
  - Se `valorPadrao != null`: negativo → `AliquotaNegativaException("padrao")`; `formaAplicacao == null` → `FormaAplicacaoNaoDefinidaException`; `ACRESCIMO` → `valorPadrao = referencia + valorPadrao`; `DECRESCIMO` → `valorPadrao = referencia − valorPadrao`; `SUBSTITUICAO` → mantém; resultado negativo → `AliquotaNegativaException("aplicavel")`.
  - Se `valorPadrao == null` e `formaAplicacao != null` → `AliquotaPadraoNaoEncontradaException`.
- JSON: `aliquotaReferencia` = `valorReferencia`; **`aliquotaPropria` = `valorPadrao` já resolvido (não o valor cru da tabela)**; `formaAplicacao` = nome do enum (`null` quando não há alíquota padrão, e então `aliquotaPropria` também é omitida). Com `WARN` para `data >= 2027-01-01` (mas ver a próxima observação: nessas datas a resposta é 404).
- [revisado] **Execução real (V0059)**: para `data` de 2026 a resposta é só `{"aliquotaReferencia":0.9}` (União), `{"aliquotaReferencia":0.1}` (UF) ou `{"aliquotaReferencia":0.0}` (município); não há linha de `ALIQUOTA_PADRAO` vigente, então `aliquotaPropria` e `formaAplicacao` saem omitidas. Para `data >= 2027-01-01` as três rotas respondem **404** (`type` `…/errors/aliquota-nao-encontrada`, `title` `Alíquota não encontrada`, `detail` `Alíquota de referencia ou padrão não encontrada para o tributo com id 2, UF null, município null e data 2027-06-01`; UF 3 → `id 3, UF 43, município null`; município → `id 4, UF null, município 4314902`). Também 404 para 2025. Os testes do projeto confirmam (`DadosAbertosControllerTest:176-198`). O `codigoUf`/`codigoMunicipio` **não é validado contra as tabelas**: `codigoUf=999` e `codigoMunicipio=1` em 2026 respondem 200 com a mesma alíquota de referência (a consulta é `LEFT JOIN`, a referência vale para qualquer UF/município). `codigoUf` ausente é 400 `Required parameter 'codigoUf' is not present.`; não numérico é 400 `Parâmetro inválido [codigoUf: x] `.
- Aritmética em `BigDecimal` exato (seção 5.3).

### 7.12 Alíquotas de IS (apoio ao NCM e NBS)

- Produto ad valorem (`AliquotaAdValoremProdutoRepository.java:26-53`): JPQL com `LIMIT 1` e `ORDER BY LENGTH(a.ncm.codigo) DESC`. SQL derivado: `SELECT aadv.AADV_VALOR FROM ALIQUOTA_AD_VALOREM_PRODUTO a JOIN ALIQUOTA_AD_VALOREM aadv ON aadv.AADV_ID = a.AAVP_AADV_ID WHERE EXISTS (SELECT 1 FROM NCM n WHERE n.NCM_CD = :ncm) AND a.AAVP_NCM_CD = SUBSTR(:ncm,1,LENGTH(a.AAVP_NCM_CD)) AND aadv.AADV_TBTO_ID = :idTributo AND :data BETWEEN a.AAVP_INICIO_VIGENCIA AND COALESCE(a.AAVP_FIM_VIGENCIA,:data) AND NOT EXISTS (exceção cujo NCM é prefixo do NCM informado) AND NOT EXISTS (exceção cujo NCM é prefixado pelo NCM da alíquota) ORDER BY LENGTH(a.AAVP_NCM_CD) DESC LIMIT 1`. Ou seja: vale o **prefixo mais longo** vigente, desde que nenhuma exceção vigente o anule. O `EXISTS` em `NCM` não filtra vigência. Devolve `AliquotaAdValoremDTO(valor)`; `valor` pode ser `NULL` (IS), e isso conta como "tem alíquota".
- Produto ad rem (`AliquotaAdRemProdutoRepository.java:29-58`): idêntico, via `ALIQUOTA_AD_REM_PRODUTO` → `ALIQUOTA_AD_REM` → `UNIDADE_MEDIDA`; devolve `AliquotaAdRemDTO(valor, unidadeMedida.sigla)`.
- Serviço ad valorem (`AliquotaAdValoremServicoRepository.java:27-54`): mesma lógica por NBS, **sem `LIMIT 1`**, com `idClassificacaoTributaria` opcional; mais de uma linha → `IncorrectResultSizeDataAccessException` capturada em `AliquotaAdValoremServicoService.java:37-45` → `ErroGenericoValidacaoException("Consulta retornou múltiplos valores quando apenas um era esperado.")` → **422** (título "Erro genérico de validação").

### 7.13 Validação de NBS/NCM aplicável (rotas 16 e 17)

`validarNbsAplicavel` (`DadosAbertosService.java:756-782`): `validarNbs` (500 se não numérico, seção 7.8); **`nbs.length() != 9` → `ValidationException("O campo NBS deve ter exatamente 9 dígitos.")` (HTTP 500 por cair em `Exception`, a confirmar)**; busca a classificação CBS/IBS (404 se não achar); chama `NbsAplicavelService.validarNbsAplicavel` (`J/domain/service/NbsAplicavelService.java:35-52`) e converte `NbsNaoVinculadaException` em `valido = false` (o resultado é sempre `true` ou `false`; as outras exceções, como `NbsCompletoNaoInformadoException`, são inalcançáveis porque o tamanho já é 9). Regra de `criticar` (`NbsAplicavelService.java:72-84`): sem linha vigente em `NBS_APLICAVEL` para a classificação ⇒ aceita; senão exige `temNbsAplicavel` e, se `temExcecaoNbsAplicavel`, também `temNbsAplicavelSemExcecao`. As consultas estão no apêndice A (`NbsAplicavelRepository.temNbsAplicavel` etc.). `NcmAplicavelService` é análogo (`NcmAplicavelService.java:38-101`, com tabela-verdade nos comentários), exige `ncm.length() == 8` (mensagem `O campo NCM deve ter exatamente 8 dígitos.`). O JSON ecoa `cClassTrib`, `nbs`/`ncm`, `dataOcorrenciaFatoGerador` (texto ISO) e `valido`.

### 7.14 Validade de DF-e para uma classificação (rota 15)

`consultarValidadeDfeClassificacaoTributaria(siglaDfe, cClassTrib, data)` (`DadosAbertosService.java:565-601`):

1. `TratamentoClassificacaoRepository.consultarValidadeDfeClassificacaoTributaria` (`:118-141`, `LIMIT 1`) devolve `[0] CLTR_ID, [1] CLTR_NOMENCLATURA, [2] TRTR_IN_EXIGE_GRUPO_DESONERACAO, [3] SITR_IND_GDIF, [4] CLTR_IND_GCREDPRESOPER, [5] SITR_IND_GIBSCBS`. Sem linha → `ClassificacaoTributariaNaoEncontradaException(cClassTrib, siglaDfe, data)` → **404**, e a mensagem usa a `siglaDfe` como terceiro `%s`: `Classificação tributária não encontrada para código X e data D (SIGLA)`.
2. Busca os tipos DF-e vigentes (seção 7.5) e **só depois** valida a sigla com `SiglasDFeEnum.getPorSiglaNormalizada(siglaDfe)` (inválida → 422, mas só se a classificação existir; classificação inexistente com sigla inválida dá 404).
3. `validoParaSiglaDfeInformado` = algum tipo vigente "corresponde" à sigla: `SiglasDFeEnum.corresponde` compara `name()` com a sigla do banco normalizada.
4. JSON: `siglaDfeInformado` (texto como veio na URL), `validoParaSiglaDfeInformado`, `nomenclatura` (= `CLTR_NOMENCLATURA`, **pode ser omitido se NULL**), `exigeGrupoTributacaoRegular` (`[2] != 0`), `permiteDiferimento` (`[3] != 0`), `possibilidadeCreditoPresumido` (`[4] == 1`), `exigeGrupoIbsCbs` (`[5] == 1`).

### 7.15 Tipos de DF-e agrupados (rota 27)

`data` opcional; ausente = `LocalDate.now()` (fuso da JVM; `DadosAbertosService.java:822-824`). `GrupoDfeRepository.buscarTiposDfeAgrupados` (`GrupoDfeRepository.java:32-44`): vigência de `TIPO_DFE` e `GRUPO_DFE`, `ORDER BY g.GRDF_ID, t.TPDF_ID`. Montagem (`:828-858`): `LinkedHashMap` por `grupoId`; `id` do grupo é `String.valueOf(grupoId)`; cada tipo vira `{codigo = SiglasDFeEnum.normalizarSigla(TPDF_SIGLA) (maiúsculas, sem espaço/hífen/sublinhado, ex.: "NFE", "NFCE"), titulo = TPDF_DESCRICAO, modelo = String.valueOf(int(TPDF_TIPO)) ou omitido se NULL, ordem = posição 1,2,… dentro do grupo}`; depois `ordem` do grupo = 1,2,3… na ordem dos ids. Grupos sem tipo vigente não aparecem. Teste: `Teste_dadosabertos_14…:76-92` (primeiro grupo `MERCADORIAS`, ordem 1, primeiro tipo `NFE` modelo `"55"`, segundo `NFCE`; segundo grupo `SERVIÇOS`).

### 7.16 Atores agrupados (rota 28)

`papel` é `PapelAtorEnum` (`FORNECEDOR`/`ADQUIRENTE`); valor desconhecido → `MethodArgumentTypeMismatchException` → **400** (teste `Teste_dadosabertos_15…:109-115`). A conversão do parâmetro usa a conversão padrão do Spring para enums (nome exato, maiúsculas); o `@JsonCreator` caso-insensível do enum **não** vale para parâmetro de URL. [revisado] Confirmado em execução: `papel=fornecedor` e `papel=X` respondem 400 `Tipo de argumento inválido`, `Parâmetro inválido [papel: fornecedor] `; só `FORNECEDOR`/`ADQUIRENTE` exatos passam. Com a base V0059, 2027-06-01 devolve 17 grupos sem `papel` (ids 1 a 17, `ordem` igual ao id) e 10 grupos com `papel=ADQUIRENTE`; data de 1900 devolve `[]`. Sem `papel`: `null` → todos. SQL em `GrupoAtorRepository.buscarAtoresAgrupados` (`GrupoAtorRepository.java:33-58`): `ATOR` ⋈ `GRUPO_ATOR`, vigência de ambos, e, se `papel != null`, `EXISTS` em `ATOR_CLASSIFICACAO` com `ATCL_IN_PAPEL = 'Fornecedor'|'Adquirente'` (`getValorBanco`) e vigência; `ORDER BY g.GRAT_ORDEM, a.ATOR_ORDEM`. Montagem (`DadosAbertosService.java:894-922`): `LinkedHashMap` por id do grupo, preservando a ordem do SQL; `{id, descricao, ordem, atores:[{id, descricao, ordem}]}`.

### 7.17 Nomenclatura (rota 29)

`NomenclaturaService.determinarNomenclatura(siglaDfe, cClassTrib, data)` (`J/domain/service/NomenclaturaService.java:50-67`; cache só de desempenho):

1. Classificação CBS/IBS por código (404 se não existe).
2. `siglaDfeCompativel`: lista `TipoDfeClassificacao` vigentes da classificação e `SiglasDFeEnum.getPorSiglaNormalizada(siglaDfe)` (**sigla inválida → 422**, mesmo que a classificação exista, pois a classificação já foi resolvida antes). Se nenhum tipo corresponde → `"SEM"`.
3. `ncmAplicavel = NcmAplicavelRepository.tem(id, data)`, `nbsAplicavel = NbsAplicavelRepository.tem(id, data)` (existência de vínculo vigente).
4. `determinarResultado` (`NomenclaturaService.java:94-115`), nesta ordem: se `cClassTrib` ∈ {`"200038"`} → `EXCECAO_NCM` para NFE/NFCE, `EXCECAO_NBS` para NFSE, `SEM` para outras; senão, se `ncmAplicavel(sigla) && !nbsAplicavel(sigla)` (NFE, NFCE) → `NCM` se há vínculo NCM, senão `SEM`; senão, se `nbsAplicavel(sigla)` (NFSE) → `MISTO` (ambos), `NCM`, `NBS` ou `SEM`; senão `SEM`.
5. `DadosAbertosService.consultarNomenclatura` (`:861-880`) monta `{siglaDfe (como veio), cClassTrib, data, nomenclatura, obrigatorio = !SEM, ncmOpcional = SEM && sigla ∈ {NFE,NFCE}, nbsOpcional = SEM && sigla == NFSE}`. Note: `EXCECAO_*` conta como obrigatório (`!sem`).

### 7.18 Redutores e transferências (rotas 30, 31, 32)

- `/redutores-compra-governamental`: `RedutorCompraGovernamentalRepository.buscarTodos` (`SELECT r FROM RedutorCompraGovernamental r ORDER BY r.inicioVigencia ASC`). Saída `[{valor, inicioVigencia, fimVigencia?}]`.
- `/transferencias-cbs`: `TransferenciaCBSRepository.buscarTodos` (`ORDER BY inicioVigencia ASC`); mesma forma.
- `/transferencias-ibs`: **não lê o banco**: lista fixa em código (`DadosAbertosService.java:693-706`): `[{"valor": 0, "inicioVigencia": "2026-01-01", "fimVigencia": "2026-12-31"}, {"valor": 100, "inicioVigencia": "2027-01-01"}]` (o `fimVigencia` do segundo é `null`, omitido). Os valores são `BigDecimal.ZERO` e `BigDecimal.valueOf(100)`, então saem `0` e `100` (sem casa decimal; diferente das tabelas, que saem `10.0`, `50.0`). [revisado] Confirmado em execução: `[{"valor":0,"inicioVigencia":"2026-01-01","fimVigencia":"2026-12-31"},{"valor":100,"inicioVigencia":"2027-01-01"}]`. Execução real das outras duas (V0059): `/redutores-compra-governamental` = `[{"valor":0.0,"inicioVigencia":"2026-01-01"}]`; `/transferencias-cbs` = `[{"valor":0.0,"inicioVigencia":"2026-01-01","fimVigencia":"2028-12-31"},{"valor":10.0,"inicioVigencia":"2029-01-01","fimVigencia":"2029-12-31"},{"valor":20.0,…2030},{"valor":30.0,…2031},{"valor":40.0,…2032},{"valor":100.0,"inicioVigencia":"2033-01-01"}]`.

## 8. Erros, códigos HTTP e mensagens

### 8.1 Mecanismo

`J/api/exceptionhandler/ApiExceptionHandler.java` (`@RestControllerAdvice`, estende `ResponseEntityExceptionHandler`). Usa o enum **`J/api/exceptionhandler/enumeration/ProblemType.java`** (import explícito em `ApiExceptionHandler.java:23`). Existe uma segunda cópia mais antiga, `J/api/exceptionhandler/ProblemType.java` (180 linhas, sem códigos `REG/CAL`), no mesmo pacote e **sem uso** (ninguém importa `exceptionhandler.ProblemType`; confirmado por busca). Não confundir.

Corpo de erro: `ProblemDetail` (RFC 9457) com, nesta ordem, `type`, `title`, `status`, `detail`, `instance`, e depois a propriedade extra `timestamp` (um `Instant` ISO, não determinístico). `instance` é o URI da requisição (inclui `/api`). O `type` é `scheme://host/errors/<path>` **sem porta e sem `/api`**, montado de `ServletUriComponentsBuilder.fromCurrentRequestUri()` (`J/api/util/HttpUtils.java:19-25`; `ProblemType.getURI`, `enumeration/ProblemType.java`). `timestamp` e `type` (host) variam por execução/ambiente: o corpus deve ignorar `timestamp` e normalizar o host.

### 8.2 Status por tipo de exceção

| Exceção (ou superclasse) | HTTP | Handler | Observação |
|---|---|---|---|
| `EntidadeNaoEncontradaException` (e subclasses: `NcmNaoEncontrada`, `NbsNaoEncontrada`, `ClassificacaoTributariaNaoEncontrada`, `UfNaoEncontrada`, `MunicipioNaoEncontrado`, `AliquotaNaoEncontrada`, `AliquotaReferenciaNaoEncontrada`, `FundamentacaoClassificacaoNaoEncontrada`, `TributoSituacaoTributariaNaoEncontrado`…) | **404** | `ApiExceptionHandler.java:126-132` | |
| `ValidacaoException` (e subclasses: `SiglaDFeNaoEncontrada`, `NbsNaoVinculada`, `NcmNaoVinculada`, `ErroGenericoValidacao`, `NomenclaturaException`…) | **422** | `ApiExceptionHandler.java:101-106` | |
| `CampoInvalidoException`, `CaptchaException`, `EstruturaInconsistenteException`, `MethodArgumentTypeMismatchException`, `HttpMessageNotReadableException`, `MethodArgumentNotValidException` | **400** | `ApiExceptionHandler.java:64-99,108-124,142-152` | |
| `ErroInternoSistemaException`, qualquer outra `Exception` | **500** | `ApiExceptionHandler.java:154-164` | inclui `jakarta.validation.ValidationException`, `NullPointerException`, `IncorrectResultSizeDataAccessException` não tratada |
| Exceções do Spring MVC tratadas pela superclasse (`MissingServletRequestParameterException`, `HttpRequestMethodNotSupportedException`, `NoResourceFoundException`, `HttpMediaTypeNotAcceptableException`…) | 400, 405, 404, 406 | `ResponseEntityExceptionHandler` | corpo `ProblemDetail` padrão do Spring (`type` = `about:blank`, `title` = frase HTTP, sem `timestamp`) |

`ProblemType.from(e)` casa **a classe exata** da exceção (`enumeration/ProblemType.java`, método `from`: `t.getClasseErro().equals(classeErro)`), com `ERRO_SISTEMA` como padrão. Consequência: uma subclasse que não esteja listada recebe `type`/`title` de "Erro de sistema não previsto" mesmo com status 404/422 vindo do handler. Os tipos listados na seção 8.9 são os que têm título próprio.

### 8.3 Mensagens e títulos das rotas de dados abertos

| Situação | HTTP | `title` | `detail` |
|---|---|---|---|
| NCM inexistente na data (rota 18) | 404 | `NCM não encontrada` | `NCM de código {ncm} não encontrada para a data {AAAA-MM-DD}` |
| NBS inexistente na data (rotas 14, 20) | 404 | `NBS não encontrada` | `NBS de código {nbs} não encontrada para a data {AAAA-MM-DD}` |
| Classificação não encontrada (rotas 9, 10, 15, 16, 17, 22, 29) | 404 | `Classificação tributária não encontrada` | `Classificação tributária não encontrada para código {cod} e data {data} ({CBS e IBS \| IS \| siglaDfe})` |
| Alíquota sem referência vigente (rotas 24-26) | 404 | `Alíquota não encontrada` | `Alíquota de referencia ou padrão não encontrada para o tributo com id {id}, UF {uf}, município {mun} e data {data}` (os `null` saem como `null`) |
| Sigla DF-e inválida | 422 | `Sigla DFe não reconhecida` | `Sigla DFe inválida: {sigla}` |
| Mais de um valor de alíquota ad valorem (NBS) | 422 | `Erro genérico de validação` | `Consulta retornou múltiplos valores quando apenas um era esperado.` |
| NCM/NBS com caracteres não numéricos ou tamanho errado (rotas 16, 17, 18, 20) | 500 ([revisado] confirmado em execução) | `Erro de sistema não previsto` | `O campo NCM deve conter somente dígitos.` / `O campo NBS deve conter somente dígitos.` / `O campo NBS deve ter exatamente 9 dígitos.` / `O campo NCM deve ter exatamente 8 dígitos.` |
| `data` ausente | 400 | `Bad Request` (corpo `about:blank`) | `Required parameter 'data' is not present.` (assertado em `DadosAbertosNcmVigentesControllerIT:…DataNaoInformada`) |
| `data` ilegível (`2026-99-99`) | 400 | `Tipo de argumento inválido` | `Parâmetro inválido [data: 2026-99-99] ` (**com espaço no final**; formato `"Parâmetro inválido [%s: %s] "`, `ApiExceptionHandler.java:77`) |
| `papel` inválido | 400 | `Tipo de argumento inválido` | `Parâmetro inválido [papel: INVALIDO] ` |
| `codigoUf`/`codigoMunicipio` não numérico | 400 | `Tipo de argumento inválido` | `Parâmetro inválido [codigoUf: x] ` |
| `idSituacaoTributaria` não numérico (rota 6) | 400 | `Tipo de argumento inválido` | idem (`Parâmetro inválido [idSituacaoTributaria: abc] `) |
| [revisado] `nbs` fora de `^\d{9}$` (rota 14) ou `cClassTrib` fora de `^\d{6}$` (rota 22) | 400 | `Bad Request` (corpo `about:blank`, sem `timestamp`) | `Validation failure` (confirmado em execução com `nbs=abc`, `nbs=12345`, `cClassTrib=abc`) |
| [revisado] `data=` (vazia) | 400 | `Bad Request` (corpo `about:blank`) | `Required parameter 'data' is not present.` (vazio conta como ausente; diferente de `data=2027-1-1`, que é `Tipo de argumento inválido`) |
| [revisado] `fornecedor`/`adquirente` não numérico (rota 12) | 400 | `Tipo de argumento inválido` | `Parâmetro inválido [fornecedor: x] ` |
| [revisado] `dataOcorrenciaFatoGerador` ausente (rotas 16, 17; o nome do parâmetro é esse, não `data`) | 400 | `Bad Request` | `Required parameter 'dataOcorrenciaFatoGerador' is not present.` |
| [revisado] Rota inexistente / método errado / `Accept` não JSON | 404 / 405 / 406 | `Not Found` / `Method Not Allowed` / `Not Acceptable` (corpo `about:blank`) | `No static resource calculadora/dados-abertos/xyz.` / `Method 'POST' is not supported.` / `Acceptable representations: [application/json].` |

`status` no corpo é o número (ex.: `404`). `type` correspondente: `…/errors/ncm-nao-encontrada`, `…/errors/nbs-nao-encontrada`, `…/errors/classificacao-tributaria-nao-encontrada`, `…/errors/aliquota-nao-encontrada`, `…/errors/sigla-dfe-nao-reconhecida`, `…/errors/tipo-argumento-invalido`, `…/errors/erro-de-sistema-nao-previsto` (path do enum; ver 8.9).

### 8.4 Parâmetros de entrada

- Parâmetros obrigatórios sem o valor: `MissingServletRequestParameterException` → 400 (ver tabela). Aplica-se a `data`, `ncm`, `nbs`, `siglaUf`, `cClassTrib` etc. (`@RequestParam` sem `required=false`).
- `LocalDate` sem `@DateTimeFormat` (todas as rotas): o Spring converte o texto usando o formatador padrão do MVC. Os testes provam que `AAAA-MM-DD` funciona e que `2026-99-99` falha com 400. [revisado] Executado contra o serviço real: `2027-1-1`, `01/01/2027`, `20270101`, `2027-06-01T00:00:00` e `1/1/27` respondem todos 400 `Tipo de argumento inválido` com `Parâmetro inválido [data: <valor>] `; só `AAAA-MM-DD` com dois dígitos passa. O port deve aceitar **só** ISO estrito e responder 400 com esse texto. `data=` vazio é outro caso (`Required parameter 'data' is not present.`, tabela 8.3).
- Datas são dados de entrada e também são ecoadas em mensagens com `LocalDate.toString()` (formato ISO).
- Strings de código (`ncm`, `nbs`, `cClassTrib`, `cst`) são usadas sem `trim` nem validação de formato, exceto onde indicado.

### 8.5 `@Pattern` nas interfaces OpenAPI

`DadosAbertosControllerOpenApi.java:872` (`cClassTrib`, `^\d{6}$`, rota 22) e `:1528` (`nbs`, `^\d{9}$`, rota 14) têm `@Pattern` na interface, mas o controlador concreto (`DadosAbertosController.java:261-265,186-191`) não os repete e a classe não tem `@Validated`. Pelo menos um teste (`DadosAbertosControllerTest:100-104,138-142`) chama as duas rotas com valores válidos e espera 200. [revisado] **Confirmado em execução: as restrições herdadas da interface SÃO aplicadas** (validação embutida de métodos do Spring 6). `GET …/classificacoes-tributarias/nbs?nbs=abc&data=2027-06-01` e `…?nbs=12345…` respondem 400, `Content-Type: application/problem+json`, corpo `{"type":"about:blank","title":"Bad Request","status":400,"detail":"Validation failure","instance":"/api/calculadora/dados-abertos/classificacoes-tributarias/nbs"}` (sem `timestamp`); idem `…/nbs-aplicaveis?cClassTrib=abc…`. A mensagem do `@Pattern` não aparece no corpo. O port deve validar `nbs` (rota 14) com `^\d{9}$` e `cClassTrib` (rota 22) com `^\d{6}$` **antes** de qualquer consulta. Em compensação, `cClassTrib` das demais rotas (9, 10, 15, 29) e `nbs` da rota 20 **não** têm `@Pattern` e passam direto (404/500). Existe ainda `@NotNull`+`@DateTimeFormat(iso = ISO.DATE)` na interface da rota 19 (`DadosAbertosControllerOpenApi.java:609-610`); `data` ausente ou mal formada se comporta como nas outras rotas (400).

### 8.6 Códigos `REG-`, `CAL-`, `VAL-`

Ver seção 8.9 e a rota `/erros` (8.8). Os códigos aparecem no corpo de observabilidade de cálculo, não nas respostas de dados abertos.

### 8.7 Cabeçalhos padrão de segurança ([revisado] confirmado em execução)

`WebSecurityConfig` (`J/config/security/WebSecurityConfig.java`): sem sessão, CSRF desligado, tudo `permitAll`, `X-Frame-Options: SAMEORIGIN` (`frameOptions(sameOrigin)`), `cors(withDefaults())` sem configuração de origem (nenhum bean `CorsConfigurationSource` foi encontrado). Os cabeçalhos padrão do Spring Security (`X-Content-Type-Options: nosniff`, `Cache-Control: no-cache, no-store, max-age=0, must-revalidate`, `Pragma: no-cache`, `Expires: 0`, `X-XSS-Protection: 0`) seriam aplicados às respostas **sem** `Cache-Control` próprio. Nenhum teste os verifica; [revisado] capturado do serviço real (V0059), sem `Accept-Encoding`: toda resposta traz `x-content-type-options: nosniff`, `x-frame-options: SAMEORIGIN`, `x-xss-protection: 0` e `vary` (nas respostas 200 JSON: `origin,access-control-request-method,access-control-request-headers,accept-encoding`; nas de erro e na `/erros` 404: `Origin, Access-Control-Request-Method, Access-Control-Request-Headers`). Rotas **sem** `Cache-Control` próprio trazem `cache-control: no-cache, no-store, max-age=0, must-revalidate`, `pragma: no-cache` e `expires: 0`; rotas com `CC1h` trazem só o `cache-control` próprio (sem `pragma` nem `expires`). `Content-Type` do sucesso é `application/json` (sem `charset`); dos erros do projeto e do Spring é `application/problem+json`; `/erros` 404 vem sem `Content-Type` e sem corpo (`content-length: 0`).

### 8.8 `GET /api/calculadora/observabilidade/erros?codigo=`

`ObservabilidadeController.java:62-67`. `ErroService.buscarPorCodigo(codigo)` (`J/domain/service/ErroService.java`): primeiro `ProblemType.fromCodigo` (`enumeration/ProblemType.java`, primeiro item cujo `CodigoErro.codigo` é igual, comparação exata e sensível a caixa); senão `CodigoValidacao.fromCodigo` (`VAL-000` a `VAL-015`). Resposta 200 `{codigo, titulo, descricao}` (`ErroDescricao`); sem correspondência → **404 sem corpo** (`ResponseEntity.notFound().build()`). `codigo` ausente → 400 do Spring. Os dados são constantes do código (tabelas 8.9 e 8.10), não do banco.

### 8.9 Catálogo `ProblemType` (copiado do fonte por script)

Fonte: `J/api/exceptionhandler/enumeration/ProblemType.java` (linha de cada item na última coluna). "Campo" é `campoDefault`; "Estado" é `EstadoItemEnum`. O `type` completo é `scheme://host/errors/<Path>`.

| Código | Enum | Exceção (classe exata) | Título | Path (`type`) | Campo | Estado | Descrição (`/erros`) | Linha |
|---|---|---|---|---|---|---|---|---|
| REG-024 | CAMPO_INVALIDO | CampoInvalidoException | Campo inválido | campo-invalido | - | INCONSISTENCIA_ENTRADA | O valor informado para o campo não é válido conforme as regras de negócio. | ProblemType.java:82 |
| REG-001 | NCM_E_NBS_SIMULTANEAS | NcmNbsSimultaneasException | NCM e NBS informadas simultaneamente | ncm-nbs-simultaneas | - | INCONSISTENCIA_ENTRADA | Apenas uma nomenclatura (NCM ou NBS) deve ser informada por item. A presença simultânea impede a classificação. | ProblemType.java:87 |
| REG-002 | NCM_NAO_ENCONTRADO | NcmNaoEncontradaException | NCM não encontrada | ncm-nao-encontrada | ncm | INCONSISTENCIA_ENTRADA | O código NCM informado não foi localizado na base de nomenclaturas vigente para a data do fato gerador. | ProblemType.java:92 |
| REG-003 | NBS_NAO_ENCONTRADO | NbsNaoEncontradaException | NBS não encontrada | nbs-nao-encontrada | nbs | INCONSISTENCIA_ENTRADA | O código NBS informado não foi localizado na base de nomenclaturas vigente para a data do fato gerador. | ProblemType.java:97 |
| REG-004 | SITUACAO_TRIBUTARIA_NAO_ENCONTRADA | SituacaoTributariaNaoEncontradaException | Situação tributária não encontrada | situacao-tributaria-nao-encontrada | cst | INCONSISTENCIA_ENTRADA | A situação tributária (CST) informada não existe na base de dados para o tributo e data do fato gerador. | ProblemType.java:102 |
| REG-005 | CLASSIFICACAO_TRIBUTARIA_NAO_ENCONTRADA | ClassificacaoTributariaNaoEncontradaException | Classificação tributária não encontrada | classificacao-tributaria-nao-encontrada | cClassTrib | INCONSISTENCIA_ENTRADA | A classificação tributária informada não foi localizada na base vigente para a data do fato gerador. | ProblemType.java:107 |
| REG-007 | ERRO_NOMENCLATURA | NomenclaturaException | Erro de nomenclatura | erro-nomenclatura | ncm | INCONSISTENCIA_ENTRADA | A nomenclatura informada apresenta inconsistência com as regras de classificação tributária vigentes. | ProblemType.java:119 |
| REG-008 | TRATAMENTO_CLASSIFICACAO_NAO_ENCONTRADO | TratamentoClassificacaoNaoEncontradoException | Tratamento de classificação não encontrado | tratamento-classificacao-nao-encontrado | cClassTrib | INCONSISTENCIA_ENTRADA | Não foi encontrado tratamento de classificação tributária para os parâmetros informados. | ProblemType.java:124 |
| REG-009 | GRUPO_TRIBUTACAO_REGULAR_NAO_INFORMADO | TributacaoRegularNaoInformadaException | Grupo de tributação regular não informado | grupo-tributacao-regular-nao-informado | tributacaoRegular | INCONSISTENCIA_ENTRADA | O grupo de tributação regular é obrigatório para a situação tributária selecionada e não foi informado. | ProblemType.java:129 |
| REG-010 | INCOMPATIBILIDADE_SUSPENSAO | IncompatibilidadeSuspensaoException | Incompatibilidade com suspensão | incompatibilidade-suspensao | tributacaoRegular/cClassTrib | INCONSISTENCIA_ENTRADA | A classificação tributária informada é incompatível com a situação de suspensão aplicada ao item. | ProblemType.java:134 |
| REG-011 | NCM_NAO_VINCULADA | NcmNaoVinculadaException | NCM não vinculada | ncm-nao-vinculada | ncm | INCONSISTENCIA_ENTRADA | O código NCM informado não está vinculado a nenhuma classificação tributária vigente. | ProblemType.java:139 |
| REG-012 | NBS_NAO_VINCULADA | NbsNaoVinculadaException | NBS não vinculada | nbs-nao-vinculada | nbs | INCONSISTENCIA_ENTRADA | O código NBS informado não está vinculado a nenhuma classificação tributária vigente. | ProblemType.java:144 |
| REG-013 | IMPOSTO_SELETIVO_NAO_INFORMADO | ImpostoSeletivoNaoInformadoException | Dados do Imposto Seletivo não informados | dados-imposto-seletivo-nao-informados | impostoSeletivo | INCONSISTENCIA_ENTRADA | Os dados do Imposto Seletivo são obrigatórios para a classificação tributária selecionada e não foram informados. | ProblemType.java:149 |
| REG-014 | IMPOSTO_SELETIVO_INFORMADO_INDEVIDAMENTE | ImpostoSeletivoInformadoIndevidamenteException | Dados do Imposto Seletivo informados indevidamente | dados-imposto-seletivo-informados-indevidamente | impostoSeletivo | INCONSISTENCIA_ENTRADA | Os dados do Imposto Seletivo foram informados, mas a classificação tributária selecionada não prevê incidência. | ProblemType.java:154 |
| REG-015 | NCM_COMPLETO_NAO_INFORMADO | NcmCompletoNaoInformadoException | NCM completo não informado | ncm-completo-nao-informado | ncm | INCONSISTENCIA_ENTRADA | O código NCM deve ser informado com todos os dígitos (completo) para a operação solicitada. | ProblemType.java:159 |
| REG-016 | NBS_COMPLETO_NAO_INFORMADO | NbsCompletoNaoInformadoException | NBS completo não informado | nbs-completo-nao-informado | nbs | INCONSISTENCIA_ENTRADA | O código NBS deve ser informado com todos os dígitos (completo) para a operação solicitada. | ProblemType.java:164 |
| REG-018 | MUNICIPIO_NAO_PERTENCE_UF | MunicipioNaoPertencenteException | Município não pertencente à UF | municipio-nao-pertencente-uf | - | INCONSISTENCIA_ENTRADA | O município informado não pertence à UF indicada na operação. | ProblemType.java:169 |
| REG-019 | MUNICIPIO_NAO_ENCONTRADO | MunicipioNaoEncontradoException | Município não encontrado | municipio-nao-encontrado | - | INCONSISTENCIA_ENTRADA | O código do município informado não foi localizado na base de dados. | ProblemType.java:174 |
| REG-020 | UF_NAO_ENCONTRADA | UfNaoEncontradaException | UF não encontrada | uf-nao-encontrada | - | INCONSISTENCIA_ENTRADA | A UF informada para a operação não foi encontrada na base de dados. | ProblemType.java:179 |
| REG-021 | DATA_FATO_GERADOR_NAO_INFORMADA | DataFatoGeradorNaoInformadaException | Data do fato gerador não informada | fato-gerador-nao-informada | - | INCONSISTENCIA_ENTRADA | A data do fato gerador é obrigatória e não foi informada na requisição. | ProblemType.java:184 |
| REG-022 | GRUPO_TRIBUTACAO_REGULAR_INFORMADO_INDEVIDAMENTE | TributacaoRegularInformadaIndevidamenteException | Grupo de tributação regular informado indevidamente | grupo-tributacao-regular-informado-indevidamente | tributacaoRegular | INCONSISTENCIA_ENTRADA | O grupo de tributação regular foi informado, mas a situação tributária selecionada não o exige. | ProblemType.java:189 |
| REG-023 | ERRO_GENERICO_VALIDACAO | ErroGenericoValidacaoException | Erro genérico de validação | erro-generico-validacao | - | INCONSISTENCIA_ENTRADA | Erro de validação que não se enquadra em nenhuma categoria específica. | ProblemType.java:194 |
| REG-025 | BASE_CALCULO_NAO_INFORMADA | BaseCalculoNaoInformadaException | Base de cálculo não informada | base-calculo-nao-informada | baseCalculo | INCONSISTENCIA_ENTRADA | A base de cálculo de CBS e IBS é obrigatória quando o grupo do Imposto Seletivo não é informado. | ProblemType.java:199 |
| REG-026 | BASE_CALCULO_INCONSISTENTE | BaseCalculoInconsistenteException | Base de cálculo inconsistente | base-calculo-inconsistente | baseCalculo | INCONSISTENCIA_ENTRADA | A base de cálculo de CBS e IBS informada difere da soma da base de cálculo do Imposto Seletivo com o Imposto Seletivo informado. | ProblemType.java:204 |
| REG-027 | BASE_CALCULO_MENOR_BASE_CALCULO_IMPOSTO_SELETIVO | BaseCalculoMenorBaseCalculoImpostoSeletivoException | Base de cálculo menor que a base de cálculo do Imposto Seletivo | base-calculo-menor-base-calculo-imposto-seletivo | baseCalculo | INCONSISTENCIA_ENTRADA | A base de cálculo de CBS e IBS informada é menor que a base de cálculo do Imposto Seletivo. | ProblemType.java:209 |
| REG-028 | TIPO_DOCUMENTO_FISCAL_NAO_ENCONTRADO | TipoDfeNaoEncontradoException | Tipo de documento fiscal não encontrado | tipo-documento-fiscal-nao-encontrado | tpDoc | INCONSISTENCIA_ENTRADA | O tipo de documento fiscal (tpDoc) informado na operação não existe ou está fora de vigência na data do fato gerador. | ProblemType.java:215 |
| REG-029 | CLASSIFICACAO_TRIBUTARIA_NAO_VINCULADA_TIPO_DOCUMENTO | ClassificacaoTributariaNaoVinculadaTipoDfeException | Classificação tributária não vinculada ao tipo de documento | classificacao-tributaria-nao-vinculada-tipo-documento | cClassTrib | INCONSISTENCIA_ENTRADA | A classificação tributária informada não possui vínculo vigente com o tipo de documento fiscal (tpDoc) da operação. | ProblemType.java:220 |
| REG-030 | NOMENCLATURA_INCOMPATIVEL_TIPO_DOCUMENTO | NomenclaturaIncompativelTipoDfeException | Nomenclatura incompatível com o tipo de documento | nomenclatura-incompativel-tipo-documento | - | INCONSISTENCIA_ENTRADA | A nomenclatura informada (NCM ou NBS) não é aceita para a classificação tributária no tipo de documento fiscal (tpDoc) da operação. | ProblemType.java:226 |
| REG-031 | NOMENCLATURA_NAO_PERMITIDA_TIPO_DOCUMENTO | NomenclaturaNaoPermitidaTipoDfeException | Nomenclatura não permitida para o tipo de documento | nomenclatura-nao-permitida-tipo-documento | - | INCONSISTENCIA_ENTRADA | O tipo de documento fiscal (tpDoc) da operação não admite o preenchimento de NCM ou NBS. | ProblemType.java:231 |
| REG-032 | IMPOSTO_SELETIVO_NAO_ADMITIDO_TIPO_DOCUMENTO | ImpostoSeletivoNaoAdmitidoTipoDfeException | Imposto Seletivo não admitido pelo tipo de documento | imposto-seletivo-nao-admitido-tipo-documento | impostoSeletivo | INCONSISTENCIA_ENTRADA | O NCM/NBS informado é tributado pelo Imposto Seletivo, mas o tipo de documento fiscal (tpDoc) da operação não admite Imposto Seletivo. | ProblemType.java:236 |
| REG-033 | NOMENCLATURA_OBRIGATORIA_NAO_INFORMADA | NomenclaturaObrigatoriaNaoInformadaException | Nomenclatura obrigatória não informada | nomenclatura-obrigatoria-nao-informada | - | INCONSISTENCIA_ENTRADA | A classificação tributária possui anexo com NCM e NBS aplicáveis e exige o preenchimento de um deles, completo, para o tipo de documento fiscal (tpDoc) da operação. | ProblemType.java:241 |
| REG-034 | BASE_CALCULO_COMPONENTES_INCONSISTENTE | BaseCalculoComponentesInconsistenteException | Base de cálculo inconsistente | base-calculo-inconsistente | baseCalculo | INCONSISTENCIA_ENTRADA | A base de cálculo declarada no item diverge da base calculada a partir dos componentes informados | ProblemType.java:246 |
| REG-035 | ALIQUOTA_IMPOSTO_SELETIVO_NAO_INFORMADA | AliquotaImpostoSeletivoNaoInformadaException | Alíquota do Imposto Seletivo não informada | aliquota-imposto-seletivo-nao-informada | aliquotasNominais/impostoSeletivo | INCONSISTENCIA_ENTRADA | A NCM/NBS possui incidência do Imposto Seletivo, mas a alíquota ainda não foi definida em lei e não foi informada pelo usuário. | ProblemType.java:251 |
| REG-036 | ALIQUOTAS_NOMINAIS_INFORMADAS_INDEVIDAMENTE | AliquotasNominaisInformadasIndevidamenteException | Alíquotas nominais informadas indevidamente | aliquotas-nominais-informadas-indevidamente | aliquotasNominais | INCONSISTENCIA_ENTRADA | As alíquotas nominais não podem ser informadas para fato gerador anterior a 01/01/2027, pois a calculadora resolve as alíquotas vigentes. | ProblemType.java:256 |
| REG-037 | ALIQUOTAS_NOMINAIS_NAO_INFORMADAS | AliquotasNominaisNaoInformadasException | Alíquotas nominais não informadas | aliquotas-nominais-nao-informadas | aliquotasNominais | INCONSISTENCIA_ENTRADA | As alíquotas nominais (cbs, ibsEstadual e ibsMunicipal) devem ser informadas para fato gerador a partir de 01/01/2027. | ProblemType.java:261 |
| CAL-001 | ALIQUOTA_NAO_ENCONTRADA | AliquotaNaoEncontradaException | Alíquota não encontrada | aliquota-nao-encontrada | null | FALHA_TECNICA | Não foi possível localizar a alíquota aplicável para os parâmetros tributários informados. | ProblemType.java:268 |
| CAL-002 | ALIQUOTA_PADRAO_NAO_ENCONTRADA | AliquotaPadraoNaoEncontradaException | Alíquota padrão não encontrada | aliquota-padrao-nao-encontrada | null | FALHA_TECNICA | A alíquota padrão (de referência) não foi encontrada na base para o tributo e período informados. | ProblemType.java:273 |
| CAL-003 | ALIQUOTA_REFERENCIA_NAO_ENCONTRADA | AliquotaReferenciaNaoEncontradaException | Alíquota de referência não encontrada | aliquota-referencia-nao-encontrada | null | FALHA_TECNICA | A alíquota de referência necessária para o cálculo não está disponível na base de dados. | ProblemType.java:278 |
| CAL-004 | ALIQUOTA_AD_REM_NAO_ENCONTRADA | AliquotaAdRemNaoEncontradaException | Alíquota ad rem não encontrada | aliquota-ad-rem-nao-encontrada | null | FALHA_TECNICA | A alíquota ad rem (valor fixo por unidade) não foi localizada para o produto e período informados. | ProblemType.java:283 |
| CAL-005 | ALIQUOTA_NEGATIVA | AliquotaNegativaException | Alíquota negativa | aliquota-negativa | null | FALHA_TECNICA | O cálculo resultou em uma alíquota negativa, o que indica inconsistência nos parâmetros tributários. | ProblemType.java:288 |
| CAL-006 | TIPO_ALIQUOTA_DESCONHECIDO | TipoAliquotaDesconhecidoException | Tipo de alíquota desconhecido | tipo-aliquota-desconhecido | null | FALHA_TECNICA | O tipo de alíquota retornado pela base de dados não é reconhecido pelo sistema. | ProblemType.java:293 |
| CAL-007 | ERRO_FALTA_IMPLEMENTACAO | ErroFaltaImplementacaoException | Classificação tributária em desenvolvimento | erro-falta-implementacao | cClassTrib | NAO_IMPLEMENTADO | A classificação tributária informada ainda não possui implementação completa no sistema. | ProblemType.java:298 |
| CAL-008 | ERRO_AVALIADOR_EXPRESSAO | ErroAvaliadorExpressaoAritmeticaException | Erro no avaliador de expressão aritmética | erro-avaliador-expressao | null | FALHA_TECNICA | Ocorreu um erro ao avaliar a expressão aritmética utilizada no cálculo do tributo. | ProblemType.java:303 |
| CAL-009 | TRATAMENTO_TRIBUTARIO_NAO_ENCONTRADO | TratamentoTributarioNaoEncontradoException | Tratamento tributário não encontrado | tratamento-tributario-nao-encontrado | null | FALHA_TECNICA | O tratamento tributário aplicável não foi localizado para a combinação de parâmetros informada. | ProblemType.java:308 |
| CAL-010 | PERCENTUAL_REDUCAO_NAO_ENCONTRADO | PercentualReducaoNaoEncontradoException | Percentual de redução não encontrado | percentual-reducao-nao-encontrado | null | FALHA_TECNICA | O percentual de redução de alíquota previsto para a classificação não foi encontrado na base. | ProblemType.java:313 |
| CAL-011 | FUNDAMENTACAO_NAO_ENCONTRADA | FundamentacaoClassificacaoNaoEncontradaException | Fundamentação não encontrada | fundamentacao-nao-encontrada | null | FALHA_TECNICA | A fundamentação legal para a classificação tributária não foi localizada na base de dados. | ProblemType.java:318 |
| CAL-012 | TRIBUTO_SITUACAO_TRIBUTARIA_NAO_ENCONTRADO | TributoSituacaoTributariaNaoEncontradoException | Tributo/situação tributária não encontrado | tributo-situacao-tributaria-nao-encontrado | null | FALHA_TECNICA | A combinação de tributo e situação tributária informada não foi localizada na base. | ProblemType.java:323 |
| CAL-999 | ERRO_INTERNO_SISTEMA | ErroInternoSistemaException | Erro interno do sistema | erro-interno-de-sistema | null | FALHA_TECNICA | Erro interno inesperado durante o processamento do cálculo. Contate o suporte se o problema persistir. | ProblemType.java:328 |
| (sem código) | FORMA_APLICACAO_NAO_DEFINIDA | FormaAplicacaoNaoDefinidaException | Forma de Aplicação de Percentual não definida | forma-aplicacao-percentual-nao-definida | - | - | - | ProblemType.java:335 |
| (sem código) | ERRO_XML | ErroXmlException | Erro de validação de XML | erro-xml | - | - | - | ProblemType.java:338 |
| (sem código) | ERRO_NEGOCIO | NegocioException | Violação de regra de negócio | erro-negocio | - | - | - | ProblemType.java:341 |
| (sem código) | ERRO_CAPTCHA | CaptchaException | Erro de Captcha | erro-captcha | - | - | - | ProblemType.java:344 |
| (sem código) | METHOD_ARGUMENT_TYPE_MISMATCH | MethodArgumentTypeMismatchException | Tipo de argumento inválido | tipo-argumento-invalido | - | - | - | ProblemType.java:347 |
| (sem código) | SIGLA_DFE_NAO_ENCONTRADA | SiglaDFeNaoEncontradaException | Sigla DFe não reconhecida | sigla-dfe-nao-reconhecida | - | - | - | ProblemType.java:350 |
| (sem código) | PLATAFORMA_DOWNLOAD_NAO_ENCONTRADA | PlataformaDownloadNaoEncontradaException | Plataforma de download não encontrada | plataforma-download-nao-encontrada | - | - | - | ProblemType.java:353 |
| (sem código) | ERRO_SISTEMA | Exception | Erro de sistema não previsto | erro-de-sistema-nao-previsto | - | - | - | ProblemType.java:356 |


### 8.10 Catálogo `CodigoValidacao`

Fonte: `J/api/exceptionhandler/enumeration/CodigoValidacao.java`.

| Código | Anotação | Título | Descrição |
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
| VAL-000 | _Desconhecido | Erro de validação não categorizado | O tipo de validação aplicado não possui uma categoria específica. |


## 9. Cache

Configuração: `application-offline.yml:113-…` (`cache.specs`), propriedades em `J/config/cache/CacheSpecs.java:23-35`, gerenciador em `J/config/cache/CaffeineCacheConfig.java:21-42` (`@EnableCaching`; `CaffeineCacheManager` + `registerCustomCache`; `expireAfterAccess`, `initialCapacity`, `maximumSize`, `recordStats`). Métricas `cache_occupancy_percent` e `cache_max_size`.

- Entradas configuradas (valores no yml): `UfRepository.consultarPorSigla` e `existeUf` (30 dias, 50), `ClassificacaoTributariaRepository.buscarClassificacaoTributaria` (1 dia, 1.600), `ClassificacaoTributariaRepository.listarCodigosClassificacoesServicoSemVinculoNbs` (1 dia, 50), `NbsAplicavelService.validarNbsAplicavel` e `NcmAplicavelService.validarNcmAplicavel` (1 dia, 100.000), `NbsRepository.existeNbs` (1.800), `NcmRepository.existeNcm` (21.000), `NbsAplicavelRepository.*` e `NcmAplicavelRepository.*`, `SituacaoTributariaRepository.existeCst`, `TipoDfeClassificacaoRepository.buscar` e `TipoDfeClassificacaoService.buscar` (50), `TratamentoClassificacaoRepository.consultarValidadeDfeClassificacaoTributaria` (50), `AliquotaPadraoRepository.buscarAliquota` (50.000), `AliquotaReferenciaRepository.buscar`, `AliquotaAdValoremProdutoRepository.buscarAliquotaAdValorem` e `AliquotaAdRemProdutoRepository.buscarAliquotaAdRem` (84.000), `RedutorCompraGovernamentalRepository.*`, `TransferenciaCBSRepository.*`, `VersaoBaseDadosService.getUltimaVersao` (30 dias, 1), `FundamentacaoClassificacaoRepository.buscar`, `PercentualReducaoRepository.buscar`, `TratamentoClassificacaoRepository.buscarTratamentoClassificacao`, `TratamentoTributarioService.buscar`, tokenização e XML.
- **Cachês usados no código mas ausentes do yml** (criados dinamicamente pelo `CaffeineCacheManager`, sem limite nem expiração): `TipoDfeClassificacaoRepository.buscarCstsComClassificacoesCbsIbs`, `…TodosDfes`, `…Is`, `GrupoDfeRepository.buscarTiposDfeAgrupados`, `GrupoAtorRepository.buscarAtoresAgrupados`, `ClassificacaoTributariaRepository.listarCodigosClassificacoesPorAtores`, `NomenclaturaService.determinarNomenclatura`, `AliquotaAdValoremProdutoRepository.existeNcmAdValorem`, `AliquotaAdValoremServicoRepository.existeNbsAdValorem`, [revisado] `TipoDfeRepository.buscarPorTipo` (cálculo). Conferido por diferença de conjuntos entre os `@Cacheable` do Java e os `name:` do yml: esses 10 são os únicos usados sem entrada no yml (`cache.specs` do yml lista 40 nomes, três deles — `TemplateTokenizerService.tokenize`, `TokenCacheService.get`, `XmlUtil.getSchema` — fora de dados abertos); nenhum `@Cacheable` do Java tem `condition`/`unless`, e as únicas chaves customizadas são as duas de `NbsAplicavelService`/`NcmAplicavelService` abaixo. Os valores de expiração do yml são `P1D` em todos, exceto `UfRepository.consultarPorSigla`, `UfRepository.existeUf`, `VersaoBaseDadosService.getUltimaVersao`, tokenizador, token e `XmlUtil.getSchema`, que são `P30D`. (Comportamento do `CaffeineCacheManager` no modo dinâmico: a confirmar.)
- A chave padrão do Spring é a lista dos argumentos do método (por exemplo `(data)` ou `(codigo, tributo, data)`); `NbsAplicavelService` e `NcmAplicavelService` usam chave `nbs:idClassificacao:data` (sem o código da classificação nem os tributos).
- Valores `null` também são guardados (padrão do Caffeine do Spring com `allowNullValues`); exceções não são guardadas.
- O banco só é lido (modo `ro`) e nunca muda durante a vida do processo; o único efeito do cache é desempenho. Há um `TODO` reconhecendo que "o cache permanece ativo mesmo após reiniciar a aplicação no perfil offline" (`NbsAplicavelService.java:33-34`); como o cache é em memória do processo, isso é anomalia de ambiente, sem relevância para o port.
- **Cache HTTP**: ver `CC1h` e `CC1h-manual` na seção 4. Rotas sem `Cache-Control` explícito recebem os cabeçalhos do Spring Security (8.7).

Recomendação para o port: nenhum cache é necessário para paridade. Para desempenho, cachear `existeNcm`/`existeNbs`/`buscarDescricao*` e as listas estáticas por `data` basta.

## 10. `/versao` e perfil offline

### 10.1 `GET /api/calculadora/dados-abertos/versao`

`DadosAbertosController.java:324-342`:

- `versaoApp` = `VersaoAplicacaoService.getVersaoAplicacaoDadosAbertos()` (`J/domain/service/VersaoAplicacaoService.java:31-40`): `info.app.version` (de `application-offline.yml:2`, `'@project.version@'`, filtrado pelo Maven = `1.6.1`); se contém `-SNAPSHOT-` seguido de algo, devolve o trecho a partir de `SNAPSHOT-…` (sem o hífen inicial); senão devolve a versão inteira.
- `descricaoVersaoApp` = `info.app.version` inteira.
- `versaoDb` = `VRBD_VERSAO_BASE_DADO` da última linha (maior `VRBD_ID`), esperado `V0059`; `descricaoVersaoDb` = `VRBD_DESCRICAO` (`Habilitação de 820 para NFSe.`); `dataVersaoDb` = `getData().toString()` do `LocalDate` lido de `VRBD_DATA` (esperado `2026-09-30`; o valor armazenado é `2026-09-30 00:00:00`, e o Java só mantém a parte da data — comportamento do driver). [revisado] Confirmado em execução: `GET /api/calculadora/dados-abertos/versao` devolve `{"versaoApp":"1.6.1","descricaoVersaoApp":"1.6.1","versaoDb":"V0059","descricaoVersaoDb":"Habilitação de 820 para NFSe.","dataVersaoDb":"2026-09-30","ambiente":"offline"}`, `Cache-Control: no-cache, no-store, max-age=0, must-revalidate`, ordem dos campos como na seção 6.
- `ambiente`: `String.join(",", environment.getActiveProfiles())` ou `"default"` se não houver perfil ativo; se o resultado for `"local"`, vira `"online"`. Executando com o perfil `offline`, sai `"offline"` (o teste do controlador fixa outros valores de versão porque injeta `info.app.version` próprio: `DadosAbertosControllerTest:277-281`).
- No port: decidir a política (valor fixo `1.6.1`, ambiente fixo `offline` ou configurável); **a versão do banco e a data devem sair da própria tabela**.
- [revisado] **Origem da versão do banco** (`VERSAO_BASE_DADO` e o cabeçalho `X-CALC-DB-VERSION`): `VersaoBaseDadosRepository.findTopByOrderByIdDesc()` (derivado do Spring Data; SQL equivalente `SELECT VRBD_ID, VRBD_DATA, VRBD_DESCRICAO, VRBD_VERSAO_BASE_DADO FROM VERSAO_BASE_DADO ORDER BY VRBD_ID DESC LIMIT 1`; `VersaoBaseDadosRepository.java:19`), entidade `VersaoBaseDados` (`id`=`VRBD_ID`, `data`=`VRBD_DATA` como `LocalDate`, `descricao`=`VRBD_DESCRICAO`, `numeroVersao`=`VRBD_VERSAO_BASE_DADO`), com cache `VersaoBaseDadosService.getUltimaVersao` (`VersaoBaseDadosService.java`). O cabeçalho `X-CALC-DB-VERSION` é `getUltimaVersao().getNumeroVersao()` (= `V0059`) e `X-CALC-APP-VERSION` é `info.app.version` inteira (= `1.6.1`), ambos montados em `VersaoAplicacaoService.getHeaders()` (`VersaoAplicacaoService.java:24-28`). Só saem nas respostas 200 de `POST /calculadora/regime-geral` (`CalculadoraTributoController.java:50-51`), de `POST /calculadora/observabilidade/regime-geral` (`ObservabilidadeController.java:50-51`) e de `XMLController.java:50`; **não** saem nas rotas de `dados-abertos` nem em `/observabilidade/erros` (conferido em execução: cabeçalhos de `/versao` e `/erros?codigo=REG-002` não os trazem). As primeiras linhas de `VERSAO_BASE_DADO` (`0.0.1` a `0.0.7`, vindas do `B0001`) têm `VRBD_DATA` só com data (`2025-02-04`); a partir de `V0002` as linhas usam `datetime('AAAA-MM-DD')` (`AAAA-MM-DD 00:00:00`); o default `strftime('%Y-%m-%dT%H:%M:%f-0300',…)` nunca é usado. Como a última linha é `V0059` (`VRBD_ID` 59, de 2026-09-30), a escolha por maior `VRBD_ID` e não por data não importa hoje.
- Cache da versão do banco: `VersaoBaseDadosService.getUltimaVersao` (30 dias); lança `IllegalStateException("Nenhuma versão de base de dados encontrada")` se a tabela estiver vazia (500).

### 10.2 `GET /api/versao/status` (perfil `offline`)

`J/api/controller/VersaoOfflineController.java:22-24` e `J/domain/service/offline/VersaoOfflineService.java:49-62`: monta a versão local e faz **chamada HTTP de saída** (`RestTemplate`) para a URL de `versao.url` (padrão `https://piloto-cbs.tributos.gov.br/servico/calculadora-consumo/api/calculadora/dados-abertos/versao`), com 3 tentativas e 2 s de espera na inicialização. Recomendação: **não portar** (depende de rede externa; fora do escopo do emissor).

## 11. Armadilhas de paridade (resumo)

1. **Ordem sem `ORDER BY`** em: `/ufs` (`findAll`); `/ufs/municipios`; `/situacoes-tributarias/imposto-seletivo`; `tiposDfeClassificacao` de cada classificação; `/classificacoes-tributarias/nbs` (duas listas concatenadas); `TRIBUTO_SITUACAO_TRIBUTARIA … LIMIT 1` nas fundamentações; empates de `ORDER BY CLTR_CD` quando há duas linhas de tratamento vigentes. O plano do SQLite depende do `sqlite_stat1` (afterMigrate) e da forma do SQL. Procedimento: gerar o `.db` com o flyway, rodar o Java e o Rust com o mesmo arquivo e comparar; onde divergir, acrescentar `ORDER BY` explícito no Rust. [revisado] **Medido contra o Java real** (`.db` regenerado, SQL derivado/literal, SQLite 3.53.4): `/ufs` (28 códigos em ordem crescente de `UF_CD`), `/ufs/municipios?siglaUf=ac` (22 códigos crescentes, `siglaUf` minúscula aceita), `/situacoes-tributarias/imposto-seletivo?data=2027-01-01` (`000,100,200,300,400,500,600`), `tiposDfeClassificacao` (7.5) e `/classificacoes-tributarias/nbs?nbs=115069000&data=2026-06-01` (78 códigos) tiveram **ordem idêntica** nas duas pontas. A lista da rota 14 **não é ordenada por código**: `…820004,820006,410027,410028,820007,820008,400002,410032…` porque o plano de `listarCodigosClassificacoesServicoSemVinculoNbs` varre `idx_classificacao_tributaria_inicio_vigencia` (`SEARCH ct USING INDEX idx_classificacao_tributaria_inicio_vigencia (CLTR_INICIO_VIGENCIA<?)`), isto é, ordem de início de vigência e depois `rowid`; ordenar por `CLTR_CD` no Rust quebraria a paridade. Para `nbs=115069000` a primeira lista (`listarCodigosClassificacoesVinculadasPorNbs`) vem **vazia**: todos os 78 códigos são da segunda lista (classificações com `CLTR_NOMENCLATURA LIKE '%NBS%'` sem vínculo em `NBS_APLICAVEL`). Para reproduzir a ordem o port precisa do mesmo conjunto de índices e das mesmas estatísticas (`sqlite_stat1`) do `.db`; com o mesmo arquivo e um SQLite equivalente o plano saiu igual.
2. **Sem deduplicação**: o Java não aplica `DISTINCT` nas listas de classificações (rotas 6, 7, 8, 11) e concatena sem deduplicar na rota 14. Reproduzir.
3. **`possuiPercentualReducao` vem de `SITR_IND_GRED`**, não do tratamento (7.4, 7.6).
4. **`dataAtualizacao` do IS** é sempre omitido (índice trocado, 7.6).
5. **`indica*` aparecem como `false`** em rotas 6, 7, 8, 10 e 13; **`tipoReceitaBrutaSimplesNacional` só aparece na rota 9**.
6. **Alíquota própria já resolvida** (`aliquotaPropria`) com `BigDecimal` exato (7.11).
7. **Decimais**: imprimir `60.0`, `0.9`; IS sem valor omite o campo; transferências de IBS imprimem `0` e `100` (7.18).
8. **Duas grafias de `Cache-Control`** (seção 4) e rotas sem cabeçalho de cache.
9. **`x-warning-dados-simulados`**: presente na rota 13 sempre que `data >= 2027-01-01` (e nas rotas 24, 25, 26 só em tese: com V0059 elas dão 404 nessas datas, ver 7.11); nas rotas 18 e 20 só com `tributadoPeloImpostoSeletivo = true`; valor `1`.
10. **Mensagens com literais**: "Alíquota de referencia ou padrão não encontrada…" (sem acento em "referencia"); `Parâmetro inválido [x: y] ` com espaço final.
11. **Validação de NCM/NBS** produz HTTP 500 e não 400/422 (7.8, 7.13) [revisado: confirmado em execução]. Exceção: `nbs` da rota 14 e `cClassTrib` da rota 22 dão 400 `Validation failure` (8.5).
12. **`nomenclatura` nula** na rota 22 pode gerar 500 (7.9) [revisado: não reproduzível com V0059; nenhuma classificação tem `nomenclatura` nula].
16. [revisado] **Alíquotas União/UF/município** respondem 404 a partir de 2027-01-01 e só trazem `aliquotaReferencia` em 2026 (7.11); `codigoUf`/`codigoMunicipio` inexistentes não dão erro.
13. `LTRIM(RTRIM(descricao,' '),' -')`: nas descrições do NCM/NBS; as listas (`/ncm/vigentes`, `/nbs/lista`, `/nbs-aplicaveis`) trazem a descrição **crua**.
14. **Sigla de DF-e**: normalização `toUpperCase` + remoção de `\s`, `-`, `_`; rotas 3, 4, 15, 29 validam (422); rota 12 só normaliza.
15. **Comparação de strings**: `TEXT` binário, sensível a maiúsculas, exceto os pontos em que o SQL aplica `LOWER`/`UPPER`.

## 12. A confirmar (o que falta e como fechar)

1. **Esquema final**: gerar o `.db` com o Flyway real (`./mvnw flyway:migrate -Dflyway.configFiles=./flyway/flyway-pro.conf`) e executar `.schema`, `SELECT name FROM sqlite_master WHERE type='index'` e `SELECT * FROM sqlite_stat1`. Fechar: colunas finais de `CLASSIFICACAO_TRIBUTARIA`/`SITUACAO_TRIBUTARIA`, CHECKs, índices e as contagens. Este levantamento só gerou o baseline. [revisado] **Fechado, exceto a passagem pelo Flyway real**: o esquema final, CHECKs, índices e contagens da seção 3 foram conferidos num `.db` regenerado por `executescript` (seção 2.1) e o comportamento bate com o Java real em 9 consultas. O que continua "a confirmar" é só se o `.db` produzido pelo Flyway tem exatamente o mesmo `sqlite_stat1`/`sqlite_stat4` (depende do SQLite embutido no sqlite-jdbc); para o corpus final, gere o `.db` com o Flyway e registre o SHA-256.
2. **Tipo devolvido pelo driver** para `REAL` e `INTEGER` (sqlite-jdbc + Hibernate 6): `Float` ou `Double`; `BigDecimal` a partir de `REAL` (`0.9` vs `0.90000000000000002`). Teste proposto: chamar `/classificacoes-tributarias/cbs-ibs/class-trib/{c}` para classificações com `percentualReducao*` (60.0, 100.0) e comparar bytes. [revisado] Parcialmente fechado em execução: o JSON imprime `0.0`, `100.0` (classe `200003`), `0.9`, `0.1`; `/aliquota-uniao` com 2027 **não serve** para o teste (404, ver 7.11); usar `data` de 2026.
3. **Ordem real** das consultas sem `ORDER BY` (item 11.1).
4. ~~Efeito dos `@Pattern` da interface nas rotas 14 e 22~~ [revisado] **fechado**: 400 `Bad Request` / `Validation failure` (8.5).
5. **Mensagem de `TributoSituacaoTributariaNaoEncontradoException`**: o texto-base é `"Tributo com id s% não encontrado para situação tributária com id %s e data %s"` (`J/domain/service/exception/TributoSituacaoTributariaNaoEncontradoException.java`); o `String.format` pode lançar `IllegalFormatException` (logo HTTP 500 em vez de 404). Verificar com uma situação sem tributo vigente (raro).
6. ~~Formatos de `data` aceitos e grafia do `Cache-Control`~~ [revisado] **fechado**: só ISO estrito (8.4); `max-age=3600, public` (4).
7. ~~`Content-Type` das respostas de erro e cabeçalhos de segurança~~ [revisado] **fechado** (8.7). Falta apenas conferir o corpo comprimido (gzip) com `Accept-Encoding: gzip`, não testado.
8. **Comportamento dos caches dinâmicos** não configurados no yml (seção 9): sem efeito na resposta, relevante só para desempenho do Java.
9. ~~Conversão de `papel`~~ [revisado] **fechado**: caso-sensível, minúsculo dá 400 (7.16).
10. ~~`dataVersaoDb`~~ [revisado] **fechado**: sai `"2026-09-30"` (10.1).
11. **Corpus**: a seção 2.4 exige fixar SHA-256 do `.db` e a versão `V0059`. Os testes de integração em `src/test/java/br/gov/serpro/rtc/testesintegracao/dadosabertos/` já cobrem códigos HTTP e algumas mensagens e podem alimentar o corpus, mas não gravam o corpo completo; o corpo de referência deve ser capturado do Java em execução.

### 12.12 Resultado da implementação em Rust (18/12/2026)

`src/dados/` implementa as 33 rotas e `GET /api/calculadora/observabilidade/erros`; `tests/dados_abertos_paridade.rs` compara os 413 casos de `corpus/dados-abertos/` com o Java (status, todos os cabeçalhos exceto `date` e os de transporte, corpo byte a byte): **413 de 413**, com o SQLite 3.55.0 embutido e reduzido (`scripts/sqlite-flags.sh`), banco de referência V0059 (sha256 `402be3b4...20ff4`). Nos 107 não determinísticos o teste tira só o `timestamp` (e confere o formato `Instant`); só `/dfe/grupos` sem data ou com `data=` vazia (data de hoje) fica em conferência de estrutura.

Fechado por este trabalho:
- **12.2** (tipo do `REAL`): as 7 colunas `REAL` lidas saem iguais ao Java (`0.0`, `100.0`, `0.9`, `0.1`, `3.285`) lendo `CAST(col AS TEXT)` e reescrevendo como `Double.toString` (`src/dados/real.rs`); nenhum valor da base precisa de mais de 15 dígitos (teste `reais_do_banco_fazem_ida_e_volta`).
- **12.3 e 11.1** (ordem sem `ORDER BY`): `/ufs`, municípios, situações do IS, `tiposDfeClassificacao`, rota 14 e fundamentações saem na mesma ordem do Java, sem `ORDER BY` acrescentado e com o plano do próprio SQLite (3.55.0 embutido, mais novo que o 3.53.4 do Python). A `ORDER BY ct.CLTR_CD` da rota 23 não teve empate que mudasse a ordem neste `.db`.
- **12.5**: sem situação sem tributo vigente neste `.db`; o ramo existe (devolve 500) e o texto exato do erro de formatação do Java não foi reproduzido.
- **12.11**: SHA-256 e versão do `.db` fixados no corpus e conferidos pelo `scripts/vm-build.sh` antes do teste.

Em aberto (comportamento do Java que o port não reproduz ou não pôde provar):
1. `Accept` que não aceita JSON: o Java responde 406; o port ignora o `Accept`.
2. Barra final no caminho (`/ufs/`): o Spring 6 responde 404; o roteador do port ignora a barra final e atende.
3. Conversão de `Long` pelo Spring aceita hexadecimal (`0x1A`, `#1A`) via `Long.decode`; o port aceita só decimal (com sinal e espaços removidos).
4. Parâmetro repetido (`data=a&data=b`): o Spring junta os valores; o port usa o primeiro.
5. `X-Forwarded-*`: o `type` dos erros do projeto usa `http://` + `Host` sem porta (`https` só se `x-forwarded-proto: https`); o Java depende da configuração de proxy do Tomcat.
6. Ramos que a base V0059 não exercita: `ALIQUOTA_PADRAO` vazia (acréscimo, decréscimo, alíquota negativa), `nomenclatura` nula na rota 22 (NPE), consulta com mais de uma linha onde o Java espera uma (500 ou 422). O port implementa a regra, mas sem corpus não há como provar o texto exato do erro.
7. Compressão `gzip` de transporte e `Content-Length`/`Transfer-Encoding` não fazem parte da comparação (o port não comprime).
8. `GET /api/versao/status` (perfil `offline`) não foi portado, como recomendado na seção 10.2.
9. Valor `REAL` que exija 16 ou 17 dígitos significativos, ou fora de 10^-3 a 10^7 em notação do `Double.toString`: coberto só por teste unitário (`real.rs`); a base atual não tem nenhum.


## Apêndice A. SQL/JPQL literal dos repositórios

Gerado por script a partir dos arquivos de `J/domain/repository/` (texto copiado dos blocos `@Query`/`@NativeQuery`; os números são `arquivo:linhaInicial-linhaFinal` do bloco). "JPQL/HQL" usa nomes de entidade e campo (mapeados na seção 3 pelas anotações `@Table`/`@Column` em `J/domain/model/entity/`); "SQL nativo" já usa as tabelas e colunas do banco. Dois blocos (`buscarClassificacaoTributariaCalculo`, `existeCst` etc.) são do cálculo e aparecem por completude.

### UfRepository.java

#### `UfRepository.consultarPorSigla` (UfRepository.java:20-20, JPQL/HQL)

```sql
SELECT u.codigo FROM Uf u WHERE u.sigla = UPPER(:sigla)
```

#### `UfRepository.existeUf` (UfRepository.java:24-24, JPQL/HQL)

```sql
SELECT EXISTS (SELECT 1 FROM Uf u WHERE u.sigla = UPPER(:sigla))
```

### MunicipioRepository.java

#### `MunicipioRepository.existe` (MunicipioRepository.java:22-26, JPQL/HQL)

```sql
SELECT COUNT(m) > 0
FROM Municipio m
WHERE m.codigo = :codigo AND LOWER(m.uf.sigla) = LOWER(:uf)
```

#### `MunicipioRepository.consultarTodosPorSiglaUf` (MunicipioRepository.java:31-31, JPQL/HQL)

```sql
FROM Municipio m WHERE LOWER(m.uf.sigla) = LOWER(:uf)
```

#### `MunicipioRepository.validarMunicipio` (MunicipioRepository.java:35-44, JPQL/HQL)

```sql
SELECT 
CASE 
    WHEN COUNT(m) = 0 THEN 1
    WHEN COUNT(m) > 0 AND LOWER(m.uf.sigla) != LOWER(:siglaUf) THEN 2
    ELSE 0
END
FROM Municipio m
WHERE m.codigo = :codigoMunicipio
```

### SituacaoTributariaRepository.java

#### `SituacaoTributariaRepository.consultarPorIdTributo` (SituacaoTributariaRepository.java:25-31, JPQL/HQL)

```sql
SELECT t.situacaoTributaria
FROM TributoSituacaoTributaria t
WHERE t.tributo.id = :idTributo
AND t.inicioVigencia <= :data
AND (t.fimVigencia IS NULL OR t.fimVigencia >= :data)
```

#### `SituacaoTributariaRepository.existeCst` (SituacaoTributariaRepository.java:40-49, JPQL/HQL)

```sql
SELECT EXISTS (
    SELECT 1
    FROM TributoSituacaoTributaria t
    WHERE t.tributo.id = :idTributo
    AND t.situacaoTributaria.codigo = :cst
    AND :data BETWEEN t.inicioVigencia AND COALESCE(t.fimVigencia, :data)
    AND :data BETWEEN t.situacaoTributaria.inicioVigencia AND COALESCE(t.situacaoTributaria.fimVigencia, :data)
)
```

#### `SituacaoTributariaRepository.consultarSituacaoTributariaPorCodigo` (SituacaoTributariaRepository.java:60-71, SQL nativo)

```sql
SELECT s.*
FROM SITUACAO_TRIBUTARIA s
JOIN TRIBUTO_SITUACAO_TRIBUTARIA tst ON tst.TRST_SITR_ID = s.SITR_ID
JOIN TRIBUTO t ON t.TBTO_ID = tst.TRST_TBTO_ID
WHERE COALESCE(s.SITR_CD, '') = COALESCE(:cst, '')
  AND COALESCE(t.TBTO_ID, 0) = COALESCE(:idTributo, 0)
  AND COALESCE(:data, '') BETWEEN COALESCE(tst.TRST_INICIO_VIGENCIA, '') AND COALESCE(tst.TRST_FIM_VIGENCIA, :data)
  AND COALESCE(:data, '') BETWEEN COALESCE(s.SITR_INICIO_VIGENCIA, '') AND COALESCE(s.SITR_FIM_VIGENCIA, :data)
  AND COALESCE(:data, '') BETWEEN COALESCE(t.TBTO_INICIO_VIGENCIA, '') AND COALESCE(t.TBTO_FIM_VIGENCIA, :data)
LIMIT 1
```

### TratamentoClassificacaoRepository.java

#### `TratamentoClassificacaoRepository.buscarTratamentoClassificacao` (TratamentoClassificacaoRepository.java:29-38, JPQL/HQL)

```sql
SELECT new br.gov.serpro.rtc.domain.model.dto.TratamentoClassificacaoDTO(
    t.tratamentoTributario.id,
    t.classificacaoTributaria.id,
    t.tratamentoTributario.inIncompativelComSuspensao,
    t.tratamentoTributario.inExigeGrupoDesoneracao)
FROM TratamentoClassificacao t
WHERE t.classificacaoTributaria.id = :idClassificacaoTributaria
    AND (t.inicioVigencia <= :data AND (t.fimVigencia IS NULL OR t.fimVigencia >= :data))
```

#### `TratamentoClassificacaoRepository.consultarTratamentoClassificacaoPorIdSituacaoTributaria` (TratamentoClassificacaoRepository.java:42-64, SQL nativo)

```sql
SELECT
    ct.CLTR_CD,
    ct.CLTR_DESCRICAO,
    ct.CLTR_TIPO_ALIQUOTA,
    ct.CLTR_NOMENCLATURA,
    tt.TRTR_DESCRICAO,
    tt.TRTR_IN_INCOMPATIVEL_COM_SUSPENSAO,
    tt.TRTR_IN_EXIGE_GRUPO_DESONERACAO,
    st.SITR_IND_GRED,
    ct.CLTR_ID,
    ct.CLTR_DATA_ATUALIZACAO
FROM TRATAMENTO_CLASSIFICACAO tc
JOIN CLASSIFICACAO_TRIBUTARIA ct ON tc.TRCL_CLTR_ID = ct.CLTR_ID
JOIN SITUACAO_TRIBUTARIA st ON st.SITR_ID = ct.CLTR_SITR_ID
JOIN TRATAMENTO_TRIBUTARIO tt ON tt.TRTR_ID = tc.TRCL_TRTR_ID
WHERE ct.CLTR_SITR_ID = :idSituacaoTributaria
    AND :data BETWEEN tc.TRCL_INICIO_VIGENCIA AND COALESCE(tc.TRCL_FIM_VIGENCIA, :data)
    AND :data BETWEEN ct.CLTR_INICIO_VIGENCIA AND COALESCE(ct.CLTR_FIM_VIGENCIA, :data)
    AND :data BETWEEN tt.TRTR_INICIO_VIGENCIA AND COALESCE(tt.TRTR_FIM_VIGENCIA, :data)
    AND :data BETWEEN st.SITR_INICIO_VIGENCIA AND COALESCE(st.SITR_FIM_VIGENCIA, :data)
ORDER BY ct.CLTR_CD
```

#### `TratamentoClassificacaoRepository.consultarTratamentoClassificacaoCbsIbs` (TratamentoClassificacaoRepository.java:67-113, SQL nativo)

```sql
SELECT
    ct.CLTR_ID,
    ct.CLTR_CD,
    ct.CLTR_DESCRICAO,
    ct.CLTR_TIPO_ALIQUOTA,
    ct.CLTR_NOMENCLATURA,
    tt.TRTR_DESCRICAO,
    tt.TRTR_IN_INCOMPATIVEL_COM_SUSPENSAO,
    tt.TRTR_IN_EXIGE_GRUPO_DESONERACAO,
    st.SITR_IND_GRED,
    ct.CLTR_IN_APROPRIACAO_CREDITOS_ADQUIRENTES_CBS,
    ct.CLTR_IN_APROPRIACAO_CREDITOS_ADQUIRENTES_IBS,
    ct.CLTR_IN_CREDITO_PRESUMIDO_FORNECEDOR,
    ct.CLTR_IN_CREDITO_PRESUMIDO_ADQUIRENTE,
    ct.CLTR_CREDITO_OPERACAO_ANTECEDENTE,
    -- Percentual de redução por tributo
    pr_cbs.PERE_VALOR AS PERCENTUAL_REDUCAO_CBS,
    pr_ibsuf.PERE_VALOR AS PERCENTUAL_REDUCAO_IBSUF,
    pr_ibsmun.PERE_VALOR AS PERCENTUAL_REDUCAO_IBSMUN,
    -- Dados novos da situação tributária
    st.SITR_IND_GDIF,
    ct.CLTR_DATA_ATUALIZACAO,
    ct.CLTR_TPRBSN
FROM TRATAMENTO_CLASSIFICACAO tc
JOIN CLASSIFICACAO_TRIBUTARIA ct ON tc.TRCL_CLTR_ID = ct.CLTR_ID
JOIN SITUACAO_TRIBUTARIA st ON st.SITR_ID = ct.CLTR_SITR_ID
JOIN TRATAMENTO_TRIBUTARIO tt ON tt.TRTR_ID = tc.TRCL_TRTR_ID
JOIN TRIBUTO_SITUACAO_TRIBUTARIA tst ON tst.TRST_SITR_ID = ct.CLTR_SITR_ID
-- LEFT JOINs para percentuais de redução por tributo
LEFT JOIN PERCENTUAL_REDUCAO pr_cbs ON pr_cbs.PERE_CLTR_ID = ct.CLTR_ID 
    AND pr_cbs.PERE_TBTO_ID = 2 -- CBS
    AND :data BETWEEN pr_cbs.PERE_INICIO_VIGENCIA AND COALESCE(pr_cbs.PERE_FIM_VIGENCIA, :data)
LEFT JOIN PERCENTUAL_REDUCAO pr_ibsuf ON pr_ibsuf.PERE_CLTR_ID = ct.CLTR_ID 
    AND pr_ibsuf.PERE_TBTO_ID = 3 -- IBSUF
    AND :data BETWEEN pr_ibsuf.PERE_INICIO_VIGENCIA AND COALESCE(pr_ibsuf.PERE_FIM_VIGENCIA, :data)
LEFT JOIN PERCENTUAL_REDUCAO pr_ibsmun ON pr_ibsmun.PERE_CLTR_ID = ct.CLTR_ID 
    AND pr_ibsmun.PERE_TBTO_ID = 4 -- IBSMun
    AND :data BETWEEN pr_ibsmun.PERE_INICIO_VIGENCIA AND COALESCE(pr_ibsmun.PERE_FIM_VIGENCIA, :data)
WHERE :data BETWEEN tc.TRCL_INICIO_VIGENCIA AND COALESCE(tc.TRCL_FIM_VIGENCIA, :data)
  AND :data BETWEEN ct.CLTR_INICIO_VIGENCIA AND COALESCE(ct.CLTR_FIM_VIGENCIA, :data)
  AND :data BETWEEN tt.TRTR_INICIO_VIGENCIA AND COALESCE(tt.TRTR_FIM_VIGENCIA, :data)
  AND :data BETWEEN tst.TRST_INICIO_VIGENCIA AND COALESCE(tst.TRST_FIM_VIGENCIA, :data)
  AND tst.TRST_TBTO_ID == 2
  AND (:codigo IS NULL OR ct.CLTR_CD = :codigo)
ORDER BY ct.CLTR_CD
```

#### `TratamentoClassificacaoRepository.consultarValidadeDfeClassificacaoTributaria` (TratamentoClassificacaoRepository.java:119-140, SQL nativo)

```sql
SELECT
    ct.CLTR_ID, ----------------------------- [0] idClassificacaoTributaria
    ct.CLTR_NOMENCLATURA, ------------------- [1] nomenclatura
    tt.TRTR_IN_EXIGE_GRUPO_DESONERACAO, ----- [2] exigeGrupoTributacaoRegular
    st.SITR_IND_GDIF, ----------------------- [3] permiteDiferimento
    ct.CLTR_IND_GCREDPRESOPER, -------------- [4] possibilidadeCreditoPresumido
    st.SITR_IND_GIBSCBS --------------------- [5] exigeGrupoIbsCbs
FROM TRATAMENTO_CLASSIFICACAO tc
INNER JOIN CLASSIFICACAO_TRIBUTARIA ct ON tc.TRCL_CLTR_ID = ct.CLTR_ID
    AND :data BETWEEN ct.CLTR_INICIO_VIGENCIA AND COALESCE(ct.CLTR_FIM_VIGENCIA, :data)
INNER JOIN SITUACAO_TRIBUTARIA st ON st.SITR_ID = ct.CLTR_SITR_ID
    AND :data BETWEEN st.SITR_INICIO_VIGENCIA AND COALESCE(st.SITR_FIM_VIGENCIA, :data)
INNER JOIN TRATAMENTO_TRIBUTARIO tt ON tt.TRTR_ID = tc.TRCL_TRTR_ID
    AND :data BETWEEN tt.TRTR_INICIO_VIGENCIA AND COALESCE(tt.TRTR_FIM_VIGENCIA, :data)
INNER JOIN TRIBUTO_SITUACAO_TRIBUTARIA tst ON tst.TRST_SITR_ID = st.SITR_ID
    AND tst.TRST_TBTO_ID = 2
    AND :data BETWEEN tst.TRST_INICIO_VIGENCIA AND COALESCE(tst.TRST_FIM_VIGENCIA, :data)
WHERE ct.CLTR_CD = :codigoClassificacaoTributaria
  AND :data BETWEEN tc.TRCL_INICIO_VIGENCIA AND COALESCE(tc.TRCL_FIM_VIGENCIA, :data)
LIMIT 1
```

#### `TratamentoClassificacaoRepository.consultarTratamentoClassificacaoImpostoSeletivo` (TratamentoClassificacaoRepository.java:143-170, SQL nativo)

```sql
SELECT
    ct.CLTR_ID,
    ct.CLTR_CD,
    ct.CLTR_DESCRICAO,
    ct.CLTR_TIPO_ALIQUOTA,
    ct.CLTR_NOMENCLATURA,
    tt.TRTR_DESCRICAO,
    tt.TRTR_IN_INCOMPATIVEL_COM_SUSPENSAO,
    tt.TRTR_IN_EXIGE_GRUPO_DESONERACAO,
    st.SITR_IND_GRED,
    tt.TRTR_IN_POSSUI_PERCENTUAL_REDUCAO,
    st.SITR_IND_GDIF,
    ct.CLTR_DATA_ATUALIZACAO
FROM TRATAMENTO_CLASSIFICACAO tc
JOIN CLASSIFICACAO_TRIBUTARIA ct ON tc.TRCL_CLTR_ID = ct.CLTR_ID
JOIN SITUACAO_TRIBUTARIA st ON st.SITR_ID = ct.CLTR_SITR_ID
JOIN TRATAMENTO_TRIBUTARIO tt ON tt.TRTR_ID = tc.TRCL_TRTR_ID
JOIN TRIBUTO_SITUACAO_TRIBUTARIA tst ON tst.TRST_SITR_ID = ct.CLTR_SITR_ID
WHERE :data BETWEEN tc.TRCL_INICIO_VIGENCIA AND COALESCE(tc.TRCL_FIM_VIGENCIA, :data)
  AND :data BETWEEN ct.CLTR_INICIO_VIGENCIA AND COALESCE(ct.CLTR_FIM_VIGENCIA, :data)
  AND :data BETWEEN tt.TRTR_INICIO_VIGENCIA AND COALESCE(tt.TRTR_FIM_VIGENCIA, :data)
  AND :data BETWEEN tst.TRST_INICIO_VIGENCIA AND COALESCE(tst.TRST_FIM_VIGENCIA, :data)
  AND :data BETWEEN st.SITR_INICIO_VIGENCIA AND COALESCE(st.SITR_FIM_VIGENCIA, :data)
  AND tst.TRST_TBTO_ID == 1
  AND (:codigo IS NULL OR ct.CLTR_CD = :codigo)
ORDER BY ct.CLTR_CD
```

#### `TratamentoClassificacaoRepository.consultarTratamentoClassificacaoPorCstETributoTipo` (TratamentoClassificacaoRepository.java:175-205, SQL nativo)

```sql
SELECT
    ct.CLTR_CD,
    ct.CLTR_DESCRICAO,
    ct.CLTR_TIPO_ALIQUOTA,
    ct.CLTR_NOMENCLATURA,
    tt.TRTR_DESCRICAO,
    tt.TRTR_IN_INCOMPATIVEL_COM_SUSPENSAO,
    tt.TRTR_IN_EXIGE_GRUPO_DESONERACAO,
    st.SITR_IND_GRED,
    ct.CLTR_ID,
    ct.CLTR_DATA_ATUALIZACAO
FROM TRATAMENTO_CLASSIFICACAO tc
JOIN CLASSIFICACAO_TRIBUTARIA ct ON tc.TRCL_CLTR_ID = ct.CLTR_ID
JOIN SITUACAO_TRIBUTARIA st ON st.SITR_ID = ct.CLTR_SITR_ID
JOIN TRATAMENTO_TRIBUTARIO tt ON tt.TRTR_ID = tc.TRCL_TRTR_ID
WHERE st.SITR_CD = :cst
  AND EXISTS (
      SELECT 1 FROM TRIBUTO_SITUACAO_TRIBUTARIA tst2 
      JOIN TRIBUTO tb2 ON tst2.TRST_TBTO_ID = tb2.TBTO_ID
      WHERE tst2.TRST_SITR_ID = st.SITR_ID
      AND tb2.TBTO_SIGLA IN (:tbtoSiglas)
      AND :data BETWEEN tst2.TRST_INICIO_VIGENCIA AND COALESCE(tst2.TRST_FIM_VIGENCIA, :data)
      AND :data BETWEEN tb2.TBTO_INICIO_VIGENCIA AND COALESCE(tb2.TBTO_FIM_VIGENCIA, :data)
  )
  AND :data BETWEEN tc.TRCL_INICIO_VIGENCIA AND COALESCE(tc.TRCL_FIM_VIGENCIA, :data)
  AND :data BETWEEN ct.CLTR_INICIO_VIGENCIA AND COALESCE(ct.CLTR_FIM_VIGENCIA, :data)
  AND :data BETWEEN tt.TRTR_INICIO_VIGENCIA AND COALESCE(tt.TRTR_FIM_VIGENCIA, :data)
  AND :data BETWEEN st.SITR_INICIO_VIGENCIA AND COALESCE(st.SITR_FIM_VIGENCIA, :data)
ORDER BY ct.CLTR_CD
```

### TipoDfeClassificacaoRepository.java

#### `TipoDfeClassificacaoRepository.buscar` (TipoDfeClassificacaoRepository.java:25-29, JPQL/HQL)

```sql
FROM TipoDfeClassificacao
WHERE classificacaoTributaria.id = :idClassificacaoTributaria
AND (inicioVigencia <= :data AND (fimVigencia IS NULL OR fimVigencia >= :data))
```

#### `TipoDfeClassificacaoRepository.buscarCstsComClassificacoesCbsIbs` (TipoDfeClassificacaoRepository.java:33-50, SQL nativo)

```sql
SELECT DISTINCT
    st.SITR_ID as id_cst,
    st.SITR_CD as codigo_cst,
    st.SITR_DESCRICAO as descricao_cst,
    ct.CLTR_CD as codigo_classificacao,
    ct.CLTR_DESCRICAO as descricao_classificacao
FROM TIPO_DFE_CLASSIFICACAO tdcl
JOIN TIPO_DFE td ON tdcl.TDCL_TPDF_ID = td.TPDF_ID
JOIN CLASSIFICACAO_TRIBUTARIA ct ON tdcl.TDCL_CLTR_ID = ct.CLTR_ID
JOIN SITUACAO_TRIBUTARIA st ON ct.CLTR_SITR_ID = st.SITR_ID
JOIN TRIBUTO_SITUACAO_TRIBUTARIA tst ON tst.TRST_SITR_ID = st.SITR_ID
    AND tst.TRST_TBTO_ID != 1
    AND :data BETWEEN tst.TRST_INICIO_VIGENCIA AND COALESCE(tst.TRST_FIM_VIGENCIA, :data)
WHERE UPPER(REPLACE(REPLACE(REPLACE(td.TPDF_SIGLA, ' ', ''), '-', ''), '_', '')) = :siglaDfe
AND :data BETWEEN tdcl.TDCL_INICIO_VIGENCIA AND COALESCE(tdcl.TDCL_FIM_VIGENCIA, :data)
ORDER BY st.SITR_CD ASC, ct.CLTR_CD ASC
```

#### `TipoDfeClassificacaoRepository.buscarCstsComClassificacoesCbsIbsTodosDfes` (TipoDfeClassificacaoRepository.java:56-69, SQL nativo)

```sql
SELECT DISTINCT
    st.SITR_ID as id_cst,
    st.SITR_CD as codigo_cst,
    st.SITR_DESCRICAO as descricao_cst,
    ct.CLTR_CD as codigo_classificacao,
    ct.CLTR_DESCRICAO as descricao_classificacao
FROM CLASSIFICACAO_TRIBUTARIA ct
JOIN SITUACAO_TRIBUTARIA st ON ct.CLTR_SITR_ID = st.SITR_ID
JOIN TRIBUTO_SITUACAO_TRIBUTARIA tst ON tst.TRST_SITR_ID = st.SITR_ID
    AND tst.TRST_TBTO_ID != 1
    AND :data BETWEEN tst.TRST_INICIO_VIGENCIA AND COALESCE(tst.TRST_FIM_VIGENCIA, :data)
ORDER BY st.SITR_CD ASC, ct.CLTR_CD ASC
```

#### `TipoDfeClassificacaoRepository.buscarCstsComClassificacoesIs` (TipoDfeClassificacaoRepository.java:73-86, SQL nativo)

```sql
SELECT DISTINCT
    st.SITR_ID as id_cst,
    st.SITR_CD as codigo_cst,
    st.SITR_DESCRICAO as descricao_cst,
    ct.CLTR_CD as codigo_classificacao,
    ct.CLTR_DESCRICAO as descricao_classificacao
FROM CLASSIFICACAO_TRIBUTARIA ct
JOIN SITUACAO_TRIBUTARIA st ON ct.CLTR_SITR_ID = st.SITR_ID
JOIN TRIBUTO_SITUACAO_TRIBUTARIA tst ON tst.TRST_SITR_ID = st.SITR_ID
    AND tst.TRST_TBTO_ID = 1
    AND :data BETWEEN tst.TRST_INICIO_VIGENCIA AND COALESCE(tst.TRST_FIM_VIGENCIA, :data)
ORDER BY st.SITR_CD ASC, ct.CLTR_CD ASC
```

### GrupoDfeRepository.java

#### `GrupoDfeRepository.buscarTiposDfeAgrupados` (GrupoDfeRepository.java:32-44, SQL nativo)

```sql
SELECT
    g.GRDF_ID        AS grupo_id,
    g.GRDF_DESCRICAO AS grupo_titulo,
    t.TPDF_SIGLA     AS tipo_sigla,
    t.TPDF_DESCRICAO AS tipo_titulo,
    t.TPDF_TIPO      AS tipo_modelo
FROM TIPO_DFE t
JOIN GRUPO_DFE g ON t.TPDF_GRDF_ID = g.GRDF_ID
WHERE :data BETWEEN t.TPDF_INICIO_VIGENCIA AND COALESCE(t.TPDF_FIM_VIGENCIA, :data)
  AND :data BETWEEN g.GRDF_INICIO_VIGENCIA AND COALESCE(g.GRDF_FIM_VIGENCIA, :data)
ORDER BY g.GRDF_ID ASC, t.TPDF_ID ASC
```

### GrupoAtorRepository.java

#### `GrupoAtorRepository.buscarAtoresAgrupados` (GrupoAtorRepository.java:33-58, SQL nativo)

```sql
SELECT
    g.GRAT_ID        AS grupo_id,
    g.GRAT_DESCRICAO AS grupo_descricao,
    g.GRAT_ORDEM     AS grupo_ordem,
    a.ATOR_ID        AS ator_id,
    a.ATOR_DESCRICAO AS ator_descricao,
    a.ATOR_ORDEM     AS ator_ordem
FROM ATOR a
JOIN GRUPO_ATOR g ON a.ATOR_GRAT_ID = g.GRAT_ID
WHERE a.ATOR_INICIO_VIGENCIA <= :data
  AND (a.ATOR_FIM_VIGENCIA IS NULL OR a.ATOR_FIM_VIGENCIA >= :data)
  AND g.GRAT_INICIO_VIGENCIA <= :data
  AND (g.GRAT_FIM_VIGENCIA IS NULL OR g.GRAT_FIM_VIGENCIA >= :data)
  AND (
      :papel IS NULL
      OR EXISTS (
          SELECT 1 FROM ATOR_CLASSIFICACAO ac
          WHERE ac.ATCL_ATOR_ID = a.ATOR_ID
            AND ac.ATCL_IN_PAPEL = :papel
            AND ac.ATCL_INICIO_VIGENCIA <= :data
            AND (ac.ATCL_FIM_VIGENCIA IS NULL OR ac.ATCL_FIM_VIGENCIA >= :data)
      )
  )
ORDER BY g.GRAT_ORDEM ASC, a.ATOR_ORDEM ASC
```

### ClassificacaoTributariaRepository.java

#### `ClassificacaoTributariaRepository.buscarClassificacaoTributaria` (ClassificacaoTributariaRepository.java:32-44, SQL nativo)

```sql
SELECT ct.CLTR_ID as id, ct.CLTR_CD as codigo, ct.CLTR_NOMENCLATURA as nomenclatura, st.SITR_CD as cst
FROM CLASSIFICACAO_TRIBUTARIA ct
JOIN SITUACAO_TRIBUTARIA st ON ct.CLTR_SITR_ID = st.SITR_ID
JOIN TRIBUTO_SITUACAO_TRIBUTARIA tst ON tst.TRST_SITR_ID = st.SITR_ID
JOIN TRIBUTO tb ON tst.TRST_TBTO_ID = tb.TBTO_ID
WHERE ct.CLTR_CD = :codigo
AND tb.TBTO_ID = :idTributo
AND :data BETWEEN ct.CLTR_INICIO_VIGENCIA AND COALESCE(ct.CLTR_FIM_VIGENCIA, :data)
AND :data BETWEEN st.SITR_INICIO_VIGENCIA AND COALESCE(st.SITR_FIM_VIGENCIA, :data)
AND :data BETWEEN tst.TRST_INICIO_VIGENCIA AND COALESCE(tst.TRST_FIM_VIGENCIA, :data)
AND :data BETWEEN tb.TBTO_INICIO_VIGENCIA AND COALESCE(tb.TBTO_FIM_VIGENCIA, :data)
```

#### `ClassificacaoTributariaRepository.buscarClassificacaoTributariaCalculo` (ClassificacaoTributariaRepository.java:52-65, JPQL/HQL)

```sql
SELECT new br.gov.serpro.rtc.domain.model.dto.ClassificacaoTributariaCalculoDTO(
        ct.id, 
        ct.codigo, 
        ct.tipoAliquota, 
        ct.inGrupoMonofasiaPadrao, 
        ct.inGrupoMonofasiaReten, 
        ct.inGrupoMonofasiaRet,
        ct.inGrupoMonofasiaDiferimento,
        ct.situacaoTributaria.inGrupoReducao
)
FROM ClassificacaoTributaria ct
WHERE ct.id = :id
```

#### `ClassificacaoTributariaRepository.listarCodigosClassificacoesServicoSemVinculoNbs` (ClassificacaoTributariaRepository.java:70-80, SQL nativo)

```sql
SELECT ct.CLTR_CD
FROM CLASSIFICACAO_TRIBUTARIA ct
WHERE (ct.CLTR_NOMENCLATURA LIKE '%NBS%')
AND :data BETWEEN ct.CLTR_INICIO_VIGENCIA AND COALESCE(ct.CLTR_FIM_VIGENCIA, :data)
AND ct.CLTR_ID NOT IN (
    SELECT n.NBSA_CLTR_ID
    FROM NBS_APLICAVEL n
    WHERE :data BETWEEN n.NBSA_INICIO_VIGENCIA AND COALESCE(n.NBSA_FIM_VIGENCIA, :data)
)
```

#### `ClassificacaoTributariaRepository.listarCodigosClassificacoesPorAtores` (ClassificacaoTributariaRepository.java:98-133, SQL nativo)

```sql
SELECT ct.CLTR_CD
FROM CLASSIFICACAO_TRIBUTARIA ct
WHERE :data BETWEEN ct.CLTR_INICIO_VIGENCIA AND COALESCE(ct.CLTR_FIM_VIGENCIA, :data)
AND ( :fornecedor IS NULL
      OR NOT EXISTS (SELECT 1 FROM ATOR_CLASSIFICACAO ac
                      WHERE ac.ATCL_CLTR_ID = ct.CLTR_ID
                        AND ac.ATCL_IN_PAPEL = 'Fornecedor'
                        AND :data BETWEEN ac.ATCL_INICIO_VIGENCIA
                                      AND COALESCE(ac.ATCL_FIM_VIGENCIA, :data))
      OR EXISTS (SELECT 1 FROM ATOR_CLASSIFICACAO ac
                  WHERE ac.ATCL_CLTR_ID = ct.CLTR_ID
                    AND ac.ATCL_IN_PAPEL = 'Fornecedor'
                    AND ac.ATCL_ATOR_ID = :fornecedor
                    AND :data BETWEEN ac.ATCL_INICIO_VIGENCIA
                                  AND COALESCE(ac.ATCL_FIM_VIGENCIA, :data)) )
AND ( :adquirente IS NULL
      OR NOT EXISTS (SELECT 1 FROM ATOR_CLASSIFICACAO ac
                      WHERE ac.ATCL_CLTR_ID = ct.CLTR_ID
                        AND ac.ATCL_IN_PAPEL = 'Adquirente'
                        AND :data BETWEEN ac.ATCL_INICIO_VIGENCIA
                                      AND COALESCE(ac.ATCL_FIM_VIGENCIA, :data))
      OR EXISTS (SELECT 1 FROM ATOR_CLASSIFICACAO ac
                  WHERE ac.ATCL_CLTR_ID = ct.CLTR_ID
                    AND ac.ATCL_IN_PAPEL = 'Adquirente'
                    AND ac.ATCL_ATOR_ID = :adquirente
                    AND :data BETWEEN ac.ATCL_INICIO_VIGENCIA
                                  AND COALESCE(ac.ATCL_FIM_VIGENCIA, :data)) )
AND ( :siglaDfe IS NULL
      OR EXISTS (SELECT 1 FROM TIPO_DFE_CLASSIFICACAO tdcl
                  JOIN TIPO_DFE td ON tdcl.TDCL_TPDF_ID = td.TPDF_ID
                  WHERE tdcl.TDCL_CLTR_ID = ct.CLTR_ID
                    AND UPPER(REPLACE(REPLACE(REPLACE(td.TPDF_SIGLA, ' ', ''), '-', ''), '_', '')) = :siglaDfe
                    AND :data BETWEEN tdcl.TDCL_INICIO_VIGENCIA
                                  AND COALESCE(tdcl.TDCL_FIM_VIGENCIA, :data)) )
```

### FundamentacaoClassificacaoRepository.java

#### `FundamentacaoClassificacaoRepository.buscar` (FundamentacaoClassificacaoRepository.java:30-37, JPQL/HQL)

```sql
SELECT new br.gov.serpro.rtc.domain.model.dto.FundamentacaoClassificacaoDTO(
    fc.fundamentacaoLegal.textoCurto,
    fc.classificacaoTributaria.memoriaCalculo)
FROM FundamentacaoClassificacao fc
WHERE fc.classificacaoTributaria.id = :idClassificacaoTributaria
    AND :data BETWEEN fc.inicioVigencia AND COALESCE(fc.fimVigencia, :data)
```

#### `FundamentacaoClassificacaoRepository.buscarTodas` (FundamentacaoClassificacaoRepository.java:43-47, JPQL/HQL)

```sql
FROM FundamentacaoClassificacao fc
WHERE :data BETWEEN fc.inicioVigencia AND COALESCE(fc.fimVigencia, :data)
ORDER BY fc.classificacaoTributaria.codigo
```

### NbsRepository.java

#### `NbsRepository.buscarDescricaoNbs` (NbsRepository.java:25-30, JPQL/HQL)

```sql
SELECT LTRIM(RTRIM(n.descricao, ' '), ' -')
FROM Nbs n
WHERE n.codigo = SUBSTRING(:codigo, 1, :limite)
AND :data BETWEEN n.inicioVigencia AND COALESCE(n.fimVigencia, :data)
```

#### `NbsRepository.existeNbs` (NbsRepository.java:40-47, JPQL/HQL)

```sql
SELECT EXISTS (
    SELECT 1
    FROM Nbs n
    WHERE n.codigo = :codigo
    AND :data BETWEEN n.inicioVigencia AND COALESCE(n.fimVigencia, :data)
)
```

#### `NbsRepository.listarNbs` (NbsRepository.java:53-59, JPQL/HQL)

```sql
SELECT n
FROM Nbs n
WHERE :data BETWEEN n.inicioVigencia AND COALESCE(n.fimVigencia, :data)
AND LENGTH(n.codigo) = 9
ORDER BY n.codigo
```

### NcmRepository.java

#### `NcmRepository.buscarDescricaoNcm` (NcmRepository.java:27-32, JPQL/HQL)

```sql
SELECT LTRIM(RTRIM(n.descricao, ' '), ' -')
FROM Ncm n
WHERE n.codigo = SUBSTRING(:codigo, 1, :limite)
AND :data BETWEEN n.inicioVigencia AND COALESCE(n.fimVigencia, :data)
```

#### `NcmRepository.existeNcm` (NcmRepository.java:42-49, JPQL/HQL)

```sql
SELECT EXISTS (
    SELECT 1
    FROM Ncm n
    WHERE n.codigo = :codigo
    AND :data BETWEEN n.inicioVigencia AND COALESCE(n.fimVigencia, :data)
)
```

#### `NcmRepository.buscarTodosNcmsVigentes` (NcmRepository.java:76-85, JPQL/HQL)

```sql
SELECT DISTINCT new br.gov.serpro.rtc.api.model.output.dadosabertos.NcmVigenciaOutput(
    n.codigo,
    n.descricao
)
FROM Ncm n
WHERE :data BETWEEN n.inicioVigencia AND COALESCE(n.fimVigencia, :data)
AND LENGTH(n.codigo) = 8
ORDER BY n.codigo
```

### NbsAplicavelRepository.java

#### `NbsAplicavelRepository.temNbsAplicavel` (NbsAplicavelRepository.java:27-35, JPQL/HQL)

```sql
SELECT EXISTS (
    SELECT 1
    FROM NbsAplicavel n
    WHERE n.nbs = SUBSTRING(:nbs, 1, LENGTH(n.nbs))
    AND n.classificacaoTributaria.id = :idClassificacaoTributaria
    AND :data BETWEEN n.inicioVigencia AND COALESCE(n.fimVigencia, :data)
)
```

#### `NbsAplicavelRepository.temExcecaoNbsAplicavel` (NbsAplicavelRepository.java:43-53, JPQL/HQL)

```sql
SELECT EXISTS (
    SELECT 1
    FROM ExcecaoNbsAplicavel e
    JOIN e.nbsAplicavel n
    WHERE n.nbs = SUBSTRING(:nbs, 1, LENGTH(n.nbs))
    AND e.nbs = SUBSTRING(:nbs, 1, LENGTH(e.nbs))
    AND n.classificacaoTributaria.id = :idClassificacaoTributaria
    AND :data BETWEEN e.inicioVigencia AND COALESCE(e.fimVigencia, :data)
)
```

#### `NbsAplicavelRepository.temNbsAplicavelSemExcecao` (NbsAplicavelRepository.java:66-76, JPQL/HQL)

```sql
SELECT EXISTS (
    SELECT 1
    FROM NbsAplicavel n
    LEFT JOIN ExcecaoNbsAplicavel e ON e.nbsAplicavel.id = n.id
    WHERE n.nbs = SUBSTRING(:nbs, 1, LENGTH(n.nbs))
    AND n.classificacaoTributaria.id = :idClassificacaoTributaria
    AND :data BETWEEN n.inicioVigencia AND COALESCE(n.fimVigencia, :data)
    AND (e.id IS NULL OR :data NOT BETWEEN e.inicioVigencia AND COALESCE(e.fimVigencia, :data))
)
```

#### `NbsAplicavelRepository.tem` (NbsAplicavelRepository.java:88-94, JPQL/HQL)

```sql
SELECT EXISTS (
    SELECT 1
    FROM NbsAplicavel n
    WHERE n.classificacaoTributaria.id = :idClassificacaoTributaria
    AND :data BETWEEN n.inicioVigencia AND COALESCE(n.fimVigencia, :data))
```

#### `NbsAplicavelRepository.listarNbsAplicaveisPorClassificacao` (NbsAplicavelRepository.java:101-115, SQL nativo)

```sql
SELECT DISTINCT nbs.NBS_CD, nbs.NBS_DESCRICAO
FROM NBS_APLICAVEL n
JOIN NBS nbs ON nbs.NBS_CD = n.NBSA_NBS_CD
LEFT JOIN EXCECAO_NBS_APLICAVEL e ON e.ENBS_NBSA_ID = n.NBSA_ID 
    AND :data BETWEEN e.ENBS_INICIO_VIGENCIA AND COALESCE(e.ENBS_FIM_VIGENCIA, :data)
JOIN CLASSIFICACAO_TRIBUTARIA ct ON ct.CLTR_ID = n.NBSA_CLTR_ID
WHERE ct.CLTR_ID = :classificacaoId
AND :data BETWEEN n.NBSA_INICIO_VIGENCIA AND COALESCE(n.NBSA_FIM_VIGENCIA, :data)
AND :data BETWEEN nbs.NBS_INICIO_VIGENCIA AND COALESCE(nbs.NBS_FIM_VIGENCIA, :data)
AND :data BETWEEN ct.CLTR_INICIO_VIGENCIA AND COALESCE(ct.CLTR_FIM_VIGENCIA, :data)
AND e.ENBS_ID IS NULL
AND LENGTH(nbs.NBS_CD) = 9
ORDER BY nbs.NBS_CD
```

#### `NbsAplicavelRepository.listarCodigosClassificacoesVinculadasPorNbs` (NbsAplicavelRepository.java:121-131, SQL nativo)

```sql
SELECT ct.CLTR_CD
  FROM NBS_APLICAVEL n
  JOIN CLASSIFICACAO_TRIBUTARIA ct ON ct.CLTR_ID = n.NBSA_CLTR_ID
  LEFT JOIN EXCECAO_NBS_APLICAVEL e ON e.ENBS_NBSA_ID = n.NBSA_ID
    AND :data BETWEEN e.ENBS_INICIO_VIGENCIA AND COALESCE(e.ENBS_FIM_VIGENCIA, :data)
 WHERE n.NBSA_NBS_CD = :nbs
   AND :data BETWEEN n.NBSA_INICIO_VIGENCIA AND COALESCE(n.NBSA_FIM_VIGENCIA, :data)
   AND :data BETWEEN ct.CLTR_INICIO_VIGENCIA AND COALESCE(ct.CLTR_FIM_VIGENCIA, :data)
   AND e.ENBS_ID IS NULL
```

#### `NbsAplicavelRepository.existeVinculoParaClassificacao` (NbsAplicavelRepository.java:135-140, SQL nativo)

```sql
SELECT CASE WHEN COUNT(*) > 0 THEN 1 ELSE 0 END
FROM NBS_APLICAVEL n
JOIN CLASSIFICACAO_TRIBUTARIA ct ON ct.CLTR_ID = n.NBSA_CLTR_ID
WHERE ct.CLTR_ID = :classificacaoId
```

### NcmAplicavelRepository.java

#### `NcmAplicavelRepository.temNcmAplicavel` (NcmAplicavelRepository.java:25-33, JPQL/HQL)

```sql
SELECT EXISTS (
    SELECT 1
    FROM NcmAplicavel n
    WHERE n.ncm = SUBSTRING(:ncm, 1, LENGTH(n.ncm))
    AND n.classificacaoTributaria.id = :idClassificacaoTributaria
    AND :data BETWEEN n.inicioVigencia AND COALESCE(n.fimVigencia, :data)
)
```

#### `NcmAplicavelRepository.temExcecaoNcmAplicavel` (NcmAplicavelRepository.java:40-50, JPQL/HQL)

```sql
SELECT EXISTS (
    SELECT 1
    FROM ExcecaoNcmAplicavel e
    JOIN e.ncmAplicavel n
    WHERE n.ncm = SUBSTRING(:ncm, 1, LENGTH(n.ncm))
    AND e.ncm = SUBSTRING(:ncm, 1, LENGTH(e.ncm))
    AND n.classificacaoTributaria.id = :idClassificacaoTributaria
    AND :data BETWEEN e.inicioVigencia AND COALESCE(e.fimVigencia, :data)
)
```

#### `NcmAplicavelRepository.temNcmAplicavelSemExcecao` (NcmAplicavelRepository.java:62-72, JPQL/HQL)

```sql
SELECT EXISTS (
    SELECT 1
    FROM NcmAplicavel n
    LEFT JOIN ExcecaoNcmAplicavel e ON e.ncmAplicavel.id = n.id
    WHERE n.ncm = SUBSTRING(:ncm, 1, LENGTH(n.ncm))
    AND n.classificacaoTributaria.id = :idClassificacaoTributaria
    AND :data BETWEEN n.inicioVigencia AND COALESCE(n.fimVigencia, :data)
    AND (e.id IS NULL OR :data NOT BETWEEN e.inicioVigencia AND COALESCE(e.fimVigencia, :data))
)
```

#### `NcmAplicavelRepository.tem` (NcmAplicavelRepository.java:83-90, JPQL/HQL)

```sql
SELECT EXISTS (
    SELECT 1
    FROM NcmAplicavel n
    WHERE n.classificacaoTributaria.id = :idClassificacaoTributaria
    AND :data BETWEEN n.inicioVigencia AND COALESCE(n.fimVigencia, :data)
)
```

### AliquotaPadraoRepository.java

#### `AliquotaPadraoRepository.buscarAliquota` (AliquotaPadraoRepository.java:25-47, JPQL/HQL)

```sql
SELECT new br.gov.serpro.rtc.domain.model.dto.AliquotaResultadoDTO(
    r.valor, 
    p.valor, 
    p.formaAplicacao
)
FROM AliquotaReferencia r
LEFT JOIN AliquotaPadrao p
    ON p.aliquotaReferencia.id = r.id
    AND (
        (:municipio IS NULL AND p.municipio IS NULL) OR
        (:municipio IS NOT NULL AND p.municipio.codigo = :municipio)
    )
    AND (
        (:codigoUf IS NULL AND p.uf.codigo IS NULL) OR
        (:codigoUf IS NOT NULL AND p.uf.codigo = :codigoUf)
    )
    AND p.inicioVigencia <= :data
    AND (p.fimVigencia IS NULL OR p.fimVigencia >= :data)
WHERE r.tributo.id = :idTributo
    AND r.inicioVigencia <= :data
    AND (r.fimVigencia IS NULL OR r.fimVigencia >= :data)
```

### AliquotaReferenciaRepository.java

#### `AliquotaReferenciaRepository.buscar` (AliquotaReferenciaRepository.java:24-29, JPQL/HQL)

```sql
SELECT ar.valor
FROM AliquotaReferencia ar
WHERE ar.tributo.id = :idTributo
AND :data BETWEEN ar.inicioVigencia AND COALESCE(ar.fimVigencia, :data)
```

### AliquotaAdValoremProdutoRepository.java

#### `AliquotaAdValoremProdutoRepository.buscarAliquotaAdValorem` (AliquotaAdValoremProdutoRepository.java:26-53, JPQL/HQL)

```sql
SELECT new br.gov.serpro.rtc.domain.model.dto.AliquotaAdValoremDTO(a.aliquotaAdValorem.valor)
FROM AliquotaAdValoremProduto a
WHERE EXISTS (
    SELECT 1
    FROM Ncm n
    WHERE n.codigo = :ncm
)
AND a.ncm.codigo = SUBSTRING(:ncm, 1, LENGTH(a.ncm.codigo))
AND a.aliquotaAdValorem.tributo.id = :idTributo
AND :data BETWEEN a.inicioVigencia AND COALESCE(a.fimVigencia, :data)
AND NOT EXISTS (
    SELECT 1
    FROM ExcecaoAdValoremProduto e
    WHERE e.ncm.codigo = SUBSTRING(:ncm, 1, LENGTH(e.ncm.codigo))
    AND e.aliquotaAdValoremProduto.id = a.id
    AND :data BETWEEN e.inicioVigencia AND COALESCE(e.fimVigencia, :data)
)
AND NOT EXISTS (
    SELECT 1
    FROM ExcecaoAdValoremProduto e
    WHERE e.ncm.codigo = SUBSTRING(a.ncm.codigo, 1, LENGTH(e.ncm.codigo))
    AND e.aliquotaAdValoremProduto.id = a.id
    AND :data BETWEEN e.inicioVigencia AND COALESCE(e.fimVigencia, :data)
)
ORDER BY LENGTH(a.ncm.codigo) DESC
LIMIT 1
```

#### `AliquotaAdValoremProdutoRepository.existeNcmAdValorem` (AliquotaAdValoremProdutoRepository.java:60-85, JPQL/HQL)

```sql
SELECT count(1) > 0
FROM AliquotaAdValoremProduto a
WHERE EXISTS (
    SELECT 1
    FROM Ncm n
    WHERE n.codigo = :ncm
)
AND a.ncm.codigo = SUBSTRING(:ncm, 1, LENGTH(a.ncm.codigo))
AND a.aliquotaAdValorem.tributo.id = :#{#tributo.codigo}
AND :data BETWEEN a.inicioVigencia AND COALESCE(a.fimVigencia, :data)
AND NOT EXISTS (
    SELECT 1
    FROM ExcecaoAdValoremProduto e
    WHERE e.ncm.codigo = SUBSTRING(:ncm, 1, LENGTH(e.ncm.codigo))
    AND e.aliquotaAdValoremProduto.id = a.id
    AND :data BETWEEN e.inicioVigencia AND COALESCE(e.fimVigencia, :data)
)
AND NOT EXISTS (
    SELECT 1
    FROM ExcecaoAdValoremProduto e
    WHERE e.ncm.codigo = SUBSTRING(a.ncm.codigo, 1, LENGTH(e.ncm.codigo))
    AND e.aliquotaAdValoremProduto.id = a.id
    AND :data BETWEEN e.inicioVigencia AND COALESCE(e.fimVigencia, :data)
)
```

### AliquotaAdRemProdutoRepository.java

#### `AliquotaAdRemProdutoRepository.buscarAliquotaAdRem` (AliquotaAdRemProdutoRepository.java:29-58, JPQL/HQL)

```sql
SELECT new br.gov.serpro.rtc.domain.model.dto.AliquotaAdRemDTO(
    a.aliquotaAdRem.valor, 
    a.aliquotaAdRem.unidadeMedida.sigla)
FROM AliquotaAdRemProduto a
WHERE EXISTS (
    SELECT 1
    FROM Ncm n
    WHERE n.codigo = :ncm
)
AND a.aliquotaAdRem.tributo.id = :idTributo
AND a.ncm.codigo = SUBSTRING(:ncm, 1, LENGTH(a.ncm.codigo))
AND :data BETWEEN a.inicioVigencia AND COALESCE(a.fimVigencia, :data)
AND NOT EXISTS (
    SELECT 1
    FROM ExcecaoAdRemProduto e
    WHERE e.ncm.codigo = SUBSTRING(:ncm, 1, LENGTH(e.ncm.codigo))
    AND e.aliquotaAdRemProduto.id = a.id
    AND :data BETWEEN e.inicioVigencia AND COALESCE(e.fimVigencia, :data)
)
AND NOT EXISTS (
    SELECT 1
    FROM ExcecaoAdRemProduto e
    WHERE e.ncm.codigo = SUBSTRING(a.ncm.codigo, 1, LENGTH(e.ncm.codigo))
    AND e.aliquotaAdRemProduto.id = a.id
    AND :data BETWEEN e.inicioVigencia AND COALESCE(e.fimVigencia, :data)
)
ORDER BY LENGTH(a.ncm.codigo) DESC
LIMIT 1
```

### AliquotaAdValoremServicoRepository.java

#### `AliquotaAdValoremServicoRepository.buscarAliquotaAdValoremDto` (AliquotaAdValoremServicoRepository.java:27-54, JPQL/HQL)

```sql
SELECT new br.gov.serpro.rtc.domain.model.dto.AliquotaAdValoremDTO(a.aliquotaAdValorem.valor)
FROM AliquotaAdValoremServico a
WHERE EXISTS (
    SELECT 1
    FROM Nbs n
    WHERE n.codigo = :nbs
)
AND a.nbs.codigo = SUBSTRING(:nbs, 1, LENGTH(a.nbs.codigo))
AND a.aliquotaAdValorem.tributo.id = :idTributo
AND (:idClassificacaoTributaria IS NULL OR a.aliquotaAdValorem.classificacaoTributaria.id = :idClassificacaoTributaria)
AND :data BETWEEN a.inicioVigencia AND COALESCE(a.fimVigencia, :data)
AND NOT EXISTS (
    SELECT 1
    FROM ExcecaoAdValoremServico e
    WHERE e.nbs.codigo = SUBSTRING(:nbs, 1, LENGTH(e.nbs.codigo))
    AND e.aliquotaAdValoremServico.id = a.id
    AND :data BETWEEN e.inicioVigencia AND COALESCE(e.fimVigencia, :data)
)
AND NOT EXISTS (
    SELECT 1
    FROM ExcecaoAdValoremServico e
    WHERE e.nbs.codigo = SUBSTRING(a.nbs.codigo, 1, LENGTH(e.nbs.codigo))
    AND e.aliquotaAdValoremServico.id = a.id
    AND :data BETWEEN e.inicioVigencia AND COALESCE(e.fimVigencia, :data)
)
ORDER BY LENGTH(a.nbs.codigo) DESC
```

#### `AliquotaAdValoremServicoRepository.existeNbsAdValorem` (AliquotaAdValoremServicoRepository.java:62-87, JPQL/HQL)

```sql
SELECT count(1) > 0
FROM AliquotaAdValoremServico a
WHERE EXISTS (
    SELECT 1
    FROM Nbs n
    WHERE n.codigo = :nbs
)
AND a.nbs.codigo = SUBSTRING(:nbs, 1, LENGTH(a.nbs.codigo))
AND a.aliquotaAdValorem.tributo.id = :#{#tributo.codigo}
AND :data BETWEEN a.inicioVigencia AND COALESCE(a.fimVigencia, :data)
AND NOT EXISTS (
    SELECT 1
    FROM ExcecaoAdValoremServico e
    WHERE e.nbs.codigo = SUBSTRING(:nbs, 1, LENGTH(e.nbs.codigo))
    AND e.aliquotaAdValoremServico.id = a.id
    AND :data BETWEEN e.inicioVigencia AND COALESCE(e.fimVigencia, :data)
)
AND NOT EXISTS (
    SELECT 1
    FROM ExcecaoAdValoremServico e
    WHERE e.nbs.codigo = SUBSTRING(a.nbs.codigo, 1, LENGTH(e.nbs.codigo))
    AND e.aliquotaAdValoremServico.id = a.id
    AND :data BETWEEN e.inicioVigencia AND COALESCE(e.fimVigencia, :data)
)
```

#### `AliquotaAdValoremServicoRepository.buscarAliquotaAdValoremPorClassificacaoTributaria` (AliquotaAdValoremServicoRepository.java:92-98, SQL nativo)

```sql
SELECT aadv.AADV_VALOR
FROM ALIQUOTA_AD_VALOREM aadv
WHERE aadv.AADV_TBTO_ID = :idTributo
AND aadv.AADV_CLTR_ID = :idClassificacaoTributaria
AND :data BETWEEN aadv.AADV_INICIO_VIGENCIA AND COALESCE(aadv.AADV_FIM_VIGENCIA, :data)
```

### RedutorCompraGovernamentalRepository.java

#### `RedutorCompraGovernamentalRepository.buscarValorRedutor` (RedutorCompraGovernamentalRepository.java:24-24, JPQL/HQL)

```sql
SELECT valor FROM RedutorCompraGovernamental WHERE inicioVigencia <= :data AND (fimVigencia IS NULL OR fimVigencia >= :data)
```

#### `RedutorCompraGovernamentalRepository.buscarTodos` (RedutorCompraGovernamentalRepository.java:28-28, JPQL/HQL)

```sql
SELECT r FROM RedutorCompraGovernamental r ORDER BY r.inicioVigencia ASC
```

### TransferenciaCBSRepository.java

#### `TransferenciaCBSRepository.getPercentualTransferencia` (TransferenciaCBSRepository.java:23-23, JPQL/HQL)

```sql
SELECT valor FROM TransferenciaCBS WHERE inicioVigencia <= :data AND (fimVigencia IS NULL OR fimVigencia >= :data)
```

#### `TransferenciaCBSRepository.buscarTodos` (TransferenciaCBSRepository.java:27-27, JPQL/HQL)

```sql
SELECT t FROM TransferenciaCBS t ORDER BY t.inicioVigencia ASC
```

### VersaoBaseDadosRepository.java

[revisado] Sem `@Query`: método derivado do Spring Data `Optional<VersaoBaseDados> findTopByOrderByIdDesc()` (`VersaoBaseDadosRepository.java:19`). SQL equivalente (derivado; o texto exato do Hibernate não foi capturado):

```sql
SELECT VRBD_ID, VRBD_DATA, VRBD_DESCRICAO, VRBD_VERSAO_BASE_DADO
FROM VERSAO_BASE_DADO
ORDER BY VRBD_ID DESC
LIMIT 1
```

### PercentualReducaoRepository.java

[revisado] Bloco que faltava neste apêndice (usado só pelo cálculo, mas é consulta de dados).

#### `PercentualReducaoRepository.buscar` (PercentualReducaoRepository.java:28-34, JPQL/HQL)

```sql
SELECT valor
FROM PercentualReducao
WHERE classificacaoTributaria.id = :idClassificacaoTributaria
AND tributo.id = :idTributo
AND (inicioVigencia <= :data AND (fimVigencia IS NULL OR fimVigencia >= :data))
```

### TipoDfeRepository.java

[revisado] Bloco que faltava neste apêndice (cálculo; cache dinâmico `TipoDfeRepository.buscarPorTipo`, 50 entradas recomendadas no comentário, mas sem entrada no yml).

#### `TipoDfeRepository.buscarPorTipo` (TipoDfeRepository.java:30-34, JPQL/HQL)

```sql
FROM TipoDfe
WHERE tipo = :tipo
AND :data BETWEEN inicioVigencia AND COALESCE(fimVigencia, :data)
```

### TributoSituacaoTributariaRepository.java

#### `TributoSituacaoTributariaRepository.consultarPorIdSituacaoTributaria` (TributoSituacaoTributariaRepository.java:23-30, SQL nativo)

```sql
SELECT t.TRST_TBTO_ID
FROM TRIBUTO_SITUACAO_TRIBUTARIA t
JOIN SITUACAO_TRIBUTARIA s ON t.TRST_SITR_ID = s.SITR_ID
WHERE t.TRST_SITR_ID = :idSituacaoTributaria
  AND :data BETWEEN t.TRST_INICIO_VIGENCIA AND COALESCE(t.TRST_FIM_VIGENCIA, :data)
LIMIT 1
```


## Apêndice B. Mapa entidade para tabela (JPQL)

Entidades em `J/domain/model/entity/`, todas com `@Id` natural (sem geração) e datas como `LocalDate`:

| Entidade | Tabela | Campo para coluna |
|---|---|---|
| `Uf` | `UF` | `codigo`=`UF_CD`, `sigla`=`UF_SIGLA`, `nome`=`UF_NOME` |
| `Municipio` | `MUNICIPIO` | `codigo`=`MUNI_CD`, `nome`=`MUNI_NOME`, `uf`→`MUNI_UF_CD` |
| `Ncm` | `NCM` | `codigo`=`NCM_CD`, `descricao`=`NCM_DESCRICAO`, `inicioVigencia`/`fimVigencia`=`NCM_INICIO_VIGENCIA`/`NCM_FIM_VIGENCIA` |
| `Nbs` | `NBS` | `codigo`=`NBS_CD`, `descricao`=`NBS_DESCRICAO`, `lc116`=`NBS_LC_116`, vigência `NBS_*` |
| `SituacaoTributaria` | `SITUACAO_TRIBUTARIA` | `codigo`=`SITR_CD`, `descricao`=`SITR_DESCRICAO`, `inGrupoReducao`=`SITR_IND_GRED`, etc. |
| `ClassificacaoTributaria` | `CLASSIFICACAO_TRIBUTARIA` | `codigo`=`CLTR_CD`, `tipoAliquota`=`CLTR_TIPO_ALIQUOTA`, `nomenclatura`=`CLTR_NOMENCLATURA`, `situacaoTributaria`→`CLTR_SITR_ID`, etc. |
| `TratamentoClassificacao` | `TRATAMENTO_CLASSIFICACAO` | `classificacaoTributaria`→`TRCL_CLTR_ID`, `tratamentoTributario`→`TRCL_TRTR_ID` |
| `TratamentoTributario` | `TRATAMENTO_TRIBUTARIO` | `descricao`=`TRTR_DESCRICAO`, `inIncompativelComSuspensao`=`TRTR_IN_INCOMPATIVEL_COM_SUSPENSAO`, `inExigeGrupoDesoneracao`=`TRTR_IN_EXIGE_GRUPO_DESONERACAO` |
| `Tributo` / `TributoSituacaoTributaria` | `TRIBUTO` / `TRIBUTO_SITUACAO_TRIBUTARIA` | `id`=`TBTO_ID`; `situacaoTributaria`→`TRST_SITR_ID`, `tributo`→`TRST_TBTO_ID` |
| `TipoDfe` / `TipoDfeClassificacao` | `TIPO_DFE` / `TIPO_DFE_CLASSIFICACAO` | `tipo`=`TPDF_TIPO` (Integer), `sigla`=`TPDF_SIGLA`, `descricao`=`TPDF_DESCRICAO`; `tipoDfe`→`TDCL_TPDF_ID` |
| `FundamentacaoClassificacao` / `FundamentacaoLegal` | `FUNDAMENTACAO_CLASSIFICACAO` / `FUNDAMENTACAO_LEGAL` | `texto`=`FDLG_TEXTO`, `textoCurto`=`FDLG_TEXTO_CURTO`, `referenciaNormativa`=`FDLG_REFERENCIA_NORMATIVA` |
| `AliquotaReferencia` / `AliquotaPadrao` | `ALIQUOTA_REFERENCIA` / `ALIQUOTA_PADRAO` | `valor`=`ALRE_VALOR`/`ALPA_VALOR` (BigDecimal); `formaAplicacao`=`ALPA_FORMA_APLICACAO` (`@Enumerated(STRING)`); `municipio`→`ALPA_MUNI_CD`, `uf`→`ALPA_UF_CD` |
| `AliquotaAdValorem` / `AliquotaAdRem` | `ALIQUOTA_AD_VALOREM` / `ALIQUOTA_AD_REM` | `valor`=`AADV_VALOR`/`AARE_VALOR`; `unidadeMedida`→`AARE_UNMD_ID` |
| `NcmAplicavel`/`ExcecaoNcmAplicavel`, `NbsAplicavel`/`ExcecaoNbsAplicavel` | `NCM_APLICAVEL`/`EXCECAO_NCM_APLICAVEL`, `NBS_APLICAVEL`/`EXCECAO_NBS_APLICAVEL` | `ncm`/`nbs` = texto do código aplicável |
| `RedutorCompraGovernamental`, `TransferenciaCBS` | `REDUTOR_COMPRA_GOVERNAMENTAL`, `TRANSFERENCIA_CBS_ENTE_GOV` | `valor`, `inicioVigencia`, `fimVigencia` |
| `GrupoDfe` | `GRUPO_DFE` | `GRDF_ID`, `GRDF_DESCRICAO` |
| `GrupoAtor` | `GRUPO_ATOR` | só `GRAT_ID` mapeado (a consulta de atores é nativa) |
| `VersaoBaseDados` | `VERSAO_BASE_DADO` | `data`=`VRBD_DATA`, `descricao`=`VRBD_DESCRICAO`, `numeroVersao`=`VRBD_VERSAO_BASE_DADO` |

Os mapeamentos das colunas boolean (`TRTR_IN_*`, `CLTR_IND_*`) estão no código dos arquivos de entidade; esta camada só usa os que aparecem nos blocos do apêndice A.
