# calculadora-rtc-rs

Port para Rust das calculadoras da reforma tributária (CBS, IBS e Imposto Seletivo) publicadas pela Receita Federal sob licença MIT:

- [calculadora-rtc-regime-regular](https://github.com/ReceitaFederal/calculadora-rtc-regime-regular) (commit `150cccbe414d4a5edea703e4f7a424af5aa222c7`, versão 1.6.1, Portaria Cotec nº 342/2026)
- [calculadora-rtc-simples-nacional](https://github.com/ReceitaFederal/calculadora-rtc-simples-nacional) (commit `a926d5a76095ac0295a6612a9a54db7ffead2396`, versão 1.0.2)

## Por quê

O original roda em Java (Spring Boot): imagem com JRE, shell e gerenciador de pacotes, mais de 150 MB e arranque lento. Este port entrega **um binário estático (Rust, alvo musl, `strip` + LTO, tamanho mínimo)** que roda em imagem `scratch` ou distroless, sem shell.

## Regra de ouro: paridade

Esta não é uma calculadora nova. Ela só vale se responder **igual ao original**, número por número. Por isso:

1. As respostas do Java (nos commits acima) são o gabarito. Um corpus de requisições e respostas é gerado a partir dos testes e do serviço original rodando.
2. Cada rota portada só é considerada pronta quando todo o corpus bate, byte a byte nos números e no formato.
3. Divergência é bug do port, nunca "melhoria". Correção de regra só entra se a Receita corrigir o original.

## Escopo (o que o emissor usa)

Regime regular: `POST /api/calculadora/regime-geral`, `/observabilidade/regime-geral`, `/nfse/base-calculo`, consultas de dados abertos (NBS, classificações, situações tributárias, fundamentações, alíquotas, erros) e `/versao`.
Simples Nacional: `POST /api/calculadora/observabilidade/simples-nacional` (e `/nao-assistido`), atividades e `/versao`.

## Estado

Em início. Ordem prevista: leitura das tabelas (SQLite gerado pelo flyway do original) → dados abertos → base de cálculo da NFS-e → regime geral → Simples Nacional → imagem `scratch` (meta: binário na casa de 2 a 4 MB, contra mais de 200 MB da imagem Java; compilado numa VM de build efêmera na Hetzner, não no Mac).

## Licença

MIT. O código original é da Receita Federal do Brasil; este port mantém o aviso de copyright dela.

## Varredura de segredos

O commit, o push e o build local passam pelo [gitleaks](https://github.com/gitleaks/gitleaks) (`scripts/gitleaks.sh`). Em clone novo, ligue os hooks com `git config core.hooksPath .githooks`.

O build roda `scripts/seguranca.sh`: além do gitleaks, que barra, o OSV-Scanner (dependências), o Trivy (Dockerfile e imagem) e o Semgrep (código) avisam sem barrar. Precisa de Docker e jq. Projeto inteiro: `scripts/seguranca.sh --tudo`.
