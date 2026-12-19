# Imagem mínima das calculadoras RTC: só o binário estático (musl) e os dois bancos, de leitura. Sem shell, sem libc.
# Contexto de build: o binário `calculadora-rtc` (cargo build --release --target x86_64-unknown-linux-musl) e os bancos
# `regular.db` (V0059) e `simples.db` (V0073), que ficam fora do git.
FROM scratch
COPY calculadora-rtc /rtc
COPY regular.db /db/regular.db
COPY simples.db /db/simples.db
USER 65532:65532
EXPOSE 8080 8082
ENTRYPOINT ["/rtc"]
