# Corpus de paridade

- `regular/`: POST do regime regular (cálculo) contra o serviço Java. Ver `regular/INDEX.md`.
- `calculo/`: ampliação com 588 casos de POST de cálculo (`regime-geral`, `observabilidade/regime-geral`, `nfse/base-calculo`) por mutação e construção a partir do doc, com o ramo mirado em cada `meta.json`. Ver `calculo/INDEX.md`.
- `simples/`: 498 casos do serviço do Simples Nacional (POST clássico e nao-assistido, GET de erros, atividades e versão), com o banco de referência V0073. Ver `simples/README.md` e `simples/INDEX.md`.
- `dados-abertos/`: GET das 33 rotas de dados abertos e de `/api/calculadora/observabilidade/erros` (413 casos). Ver `dados-abertos/INDEX.md`.

## Banco de referência

O serviço Java que gerou o corpus roda com o banco SQLite `calculadora-pro-V0059.db` (versão V0059, "Habilitação de 820 para NFSe.", gerado fora do Flyway). O arquivo **não** é versionado (`*.db` está no `.gitignore`); a cópia local fica em `~/repositorios/cw2/referencia-db/calculadora-pro-V0059.db`.

- tamanho: 5464064 bytes
- sha256: `402be3b4b82109d5b84abc001ea9380341a1185bc8cd830d36675d1d39720ff4`

Conferir antes de usar: `shasum -a 256 calculadora-pro-V0059.db`.

## O `.db` local substitui o banco do Java?

`scripts/comparar-db-corpus.py <db>` refaz com `sqlite3` (Python, somente leitura) as consultas documentadas em `docs/camada-de-dados.md` seção 7 e compara com as respostas do serviço Java, em conteúdo e ordem (lista idêntica, elemento a elemento). Resultado em 2026-12-18: **34 de 34 respostas batem**, nas rotas 1 (`/ufs`), 2 (municípios de RS, SP, DF, `rs` minúsculo e UF inexistente), 3 e 4 (situações CBS/IBS e IS, quatro datas), 5, 19 (`/ncm/vigentes`, 10507 a 10515 itens), 21 (`/nbs/lista`, 920 itens), 27 (`/dfe/grupos`), 30, 31. As rotas 1, 2 e 5 não têm `ORDER BY` no Java e a ordem natural do SQLite coincidiu com a do serviço. A resposta de `/versao` (V0059, 2026-09-30) também bate com `VERSAO_BASE_DADO`. Conclusão: o `.db` é um bom substituto do banco do Java para essas rotas. Rotas de consulta única e de classificações com muitos joins (6 a 15, 18, 20, 22, 23, 28, 29) não foram comparadas; o corpus cobre a paridade delas.

## Observações do corpus de dados abertos

- 107 dos 413 casos são não determinísticos: o campo `timestamp` dos erros `ProblemDetail`, mais `/dfe/grupos` sem `data` e com `data=` vazia (usam `LocalDate.now()`). Cabeçalho `date` sempre varia.
- Achado novo: `/dfe/grupos?data=` (vazia) responde 200 (trata como ausente), diferente das outras rotas, que respondem 400.
