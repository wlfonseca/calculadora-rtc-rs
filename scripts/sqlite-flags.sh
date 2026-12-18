# Opções de compilação do SQLite embutido (crate libsqlite3-sys, feature `bundled`).
# Lido por `source`: define RTC_SQLITE_FLAGS (reduzido) para a variável de ambiente LIBSQLITE3_FLAGS do build.
#
# Sintaxe aceita pelo build.rs do libsqlite3-sys: palavras separadas por espaço; `-DNOME[=v]`, `-UNOME`
# ou `SQLITE_NOME` (vira -D). Os `-D` padrão da crate vêm primeiro; estes vêm depois e prevalecem.
#
# O que sai (funcionalidade que o serviço nunca usa):
#   FTS3/FTS5/RTREE/DBSTAT/JSON/SOUNDEX/COLUMN_METADATA/API_ARMOR  extensões e tabelas virtuais
#   LOAD_EXTENSION                                                  sem carregar bibliotecas (segurança)
#   SHARED_CACHE, DEPRECATED, UTF16, PROGRESS_CALLBACK, TRACE,
#   AUTHORIZATION, COMPLETE, TCL_VARIABLE, GET_TABLE, INCRBLOB      APIs que a crate rusqlite não usa
#   THREADSAFE=2                                                    uma conexão por thread (sem mutex global de conexão)
#   DEFAULT_MEMSTATUS=0                                             sem contagem global de memória
#   DQS=0                                                           "aspas duplas" nunca viram texto literal
#
# O que NÃO pode sair (muda o plano, e com ele a ordem das listas sem ORDER BY, ou a leitura do .db):
#   OMIT_ANALYZE (tira a leitura de sqlite_stat1), STAT4 (o .db tem sqlite_stat4), OMIT_AUTOMATIC_INDEX
#   (os LEFT JOIN em PERCENTUAL_REDUCAO dependem dele), OMIT_OR_OPTIMIZATION, OMIT_LIKE_OPTIMIZATION,
#   OMIT_BETWEEN_OPTIMIZATION, OMIT_FLATTENER, OMIT_SUBQUERY, OMIT_TRIGGER/VIEW, OMIT_WAL.
RTC_SQLITE_FLAGS="\
-USQLITE_ENABLE_FTS3 -USQLITE_ENABLE_FTS3_PARENTHESIS -USQLITE_ENABLE_FTS5 -USQLITE_ENABLE_RTREE \
-USQLITE_ENABLE_DBSTAT_VTAB -USQLITE_ENABLE_JSON1 -USQLITE_SOUNDEX -USQLITE_ENABLE_COLUMN_METADATA \
-USQLITE_ENABLE_API_ARMOR -USQLITE_ENABLE_LOAD_EXTENSION -DSQLITE_OMIT_LOAD_EXTENSION -DSQLITE_OMIT_JSON \
-USQLITE_THREADSAFE -DSQLITE_THREADSAFE=2 -DSQLITE_DEFAULT_MEMSTATUS=0 -DSQLITE_DQS=0 \
-DSQLITE_OMIT_SHARED_CACHE -DSQLITE_OMIT_DEPRECATED -DSQLITE_OMIT_UTF16 -DSQLITE_OMIT_PROGRESS_CALLBACK \
-DSQLITE_OMIT_TRACE -DSQLITE_OMIT_AUTHORIZATION -DSQLITE_OMIT_COMPLETE -DSQLITE_OMIT_TCL_VARIABLE \
-DSQLITE_OMIT_GET_TABLE -DSQLITE_OMIT_INCRBLOB"
export RTC_SQLITE_FLAGS
