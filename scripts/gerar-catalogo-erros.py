"""Gera src/dados/catalogo.rs a partir do fonte Java (ProblemType.java e CodigoValidacao.java).
Uso: python3 -I scripts/gerar-catalogo-erros.py <pasta rtc do Java, ex.: .../src/main/java/br/gov/serpro/rtc> > src/dados/catalogo.rs
A ordem do fonte é mantida: ErroService usa o primeiro item cujo código bate."""
import re, sys, os
base = sys.argv[1]
pt = open(os.path.join(base, 'api/exceptionhandler/enumeration/ProblemType.java'), encoding='utf-8').read()
cv = open(os.path.join(base, 'api/exceptionhandler/enumeration/CodigoValidacao.java'), encoding='utf-8').read()
S = r'"((?:[^"\\]|\\.)*)"'
rp = re.compile(r'\(\s*\w+\.class,\s*' + S + r',\s*' + S + r',\s*new CodigoErro\(\s*' + S + r'[^)]*\),\s*' + S + r'\s*\)', re.S)
rv = re.compile(r'\(\s*' + S + r',\s*' + S + r',\s*' + S + r',\s*' + S + r'\s*\)', re.S)
def esc(s): return s.replace('\\\\', '\\').replace('"', '\\"')
itens = []
for t, path, cod, desc in rp.findall(pt):
    itens.append((cod, t, desc))
for ann, cod, t, desc in rv.findall(cv):
    itens.append((cod, t, desc))
print('//! Catálogo de erros REG/CAL/VAL (gerado por scripts/gerar-catalogo-erros.py; não editar à mão).')
print('//! Ordem do fonte Java: vale o primeiro item cujo código bate.\n')
print('pub const ERROS: &[(&str, &str, &str)] = &[')
for cod, t, desc in itens:
    print('    ("%s", "%s", "%s"),' % (cod, esc(t), esc(desc)))
print('];')
