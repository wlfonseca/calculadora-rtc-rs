"""Compara respostas do corpus/dados-abertos com consultas equivalentes ao .db de referência (V0059).
Uso: python3 -I scripts/comparar-db-corpus.py <caminho do calculadora-pro-V0059.db>
O .db não é versionado; ver corpus/README.md (sha256)."""
import json,sqlite3,re,collections,sys,os,glob
DB=sys.argv[1]
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','corpus','dados-abertos')
c=sqlite3.connect('file:'+DB+'?mode=ro',uri=True)
cases={}
for d in sorted(glob.glob(ROOT+'/r*')):
    rq=json.load(open(d+'/request.json')); mt=json.load(open(d+'/meta.json'))
    n=os.path.basename(d)
    cases[n]=dict(nome=n,rota=int(n[1:3]),q=list(rq['query'].items()),res=dict(status=mt['status'],body=open(d+'/response.json',encoding='utf-8').read()),nd=not mt['deterministico'])
def q(sql,*a): return c.execute(sql,a).fetchall()
def vig(col_i,col_f,d): return f"'{d}' BETWEEN {col_i} AND COALESCE({col_f}, '{d}')"
def exp(rota,x):
    d=dict(x['q']).get('data')
    if rota==1: return [dict(sigla=s,nome=n,codigo=cd) for cd,n,s in q('select UF_CD,UF_NOME,UF_SIGLA from UF')]
    if rota==2:
        return [dict(codigo=a,nome=b) for a,b in q('select m.MUNI_CD,m.MUNI_NOME from MUNICIPIO m join UF u on u.UF_CD=m.MUNI_UF_CD where lower(u.UF_SIGLA)=lower(?)',dict(x['q'])['siglaUf'])]
    if rota in(3,4):
        tf="!=1" if rota==3 else "=1"
        rows=q(f"""select distinct st.SITR_ID,st.SITR_CD,st.SITR_DESCRICAO,ct.CLTR_CD,ct.CLTR_DESCRICAO from CLASSIFICACAO_TRIBUTARIA ct join SITUACAO_TRIBUTARIA st on ct.CLTR_SITR_ID=st.SITR_ID join TRIBUTO_SITUACAO_TRIBUTARIA tst on tst.TRST_SITR_ID=st.SITR_ID and tst.TRST_TBTO_ID {tf} and {vig('tst.TRST_INICIO_VIGENCIA','tst.TRST_FIM_VIGENCIA',d)} order by st.SITR_CD,ct.CLTR_CD""")
        g=collections.OrderedDict()
        for i,cd,ds,cc,cds in rows:
            g.setdefault(cd,dict(id=i,codigo=cd,descricao=ds,classificacoesTributarias=[]))['classificacoesTributarias'].append(dict(codigo=cc,descricao=cds))
        return list(g.values())
    if rota==5:
        return [dict(id=i,codigo=cd,descricao=ds) for i,cd,ds in q(f"select s.SITR_ID,s.SITR_CD,s.SITR_DESCRICAO from TRIBUTO_SITUACAO_TRIBUTARIA t join SITUACAO_TRIBUTARIA s on s.SITR_ID=t.TRST_SITR_ID where t.TRST_TBTO_ID=1 and {vig('t.TRST_INICIO_VIGENCIA','t.TRST_FIM_VIGENCIA',d)}")]
    if rota==19:
        return [dict(ncm=a,descricao=b) for a,b in q(f"select distinct NCM_CD,NCM_DESCRICAO from NCM where {vig('NCM_INICIO_VIGENCIA','NCM_FIM_VIGENCIA',d)} and length(NCM_CD)=8 order by NCM_CD")]
    if rota==21:
        return [dict(codigo=a,descricao=b) for a,b in q(f"select NBS_CD,NBS_DESCRICAO from NBS where {vig('NBS_INICIO_VIGENCIA','NBS_FIM_VIGENCIA',d)} and length(NBS_CD)=9 order by NBS_CD")]
    if rota==27:
        rows=q(f"select g.GRDF_ID,g.GRDF_DESCRICAO,t.TPDF_SIGLA,t.TPDF_DESCRICAO,t.TPDF_TIPO from TIPO_DFE t join GRUPO_DFE g on t.TPDF_GRDF_ID=g.GRDF_ID where {vig('t.TPDF_INICIO_VIGENCIA','t.TPDF_FIM_VIGENCIA',d)} and {vig('g.GRDF_INICIO_VIGENCIA','g.GRDF_FIM_VIGENCIA',d)} order by g.GRDF_ID,t.TPDF_ID")
        g=collections.OrderedDict()
        for gid,gt,sg,tt,tm in rows:
            e=g.setdefault(gid,dict(id=str(gid),titulo=gt,tipos=[]))
            tp=dict(codigo=re.sub(r'[ _-]','',sg.upper()),titulo=tt,ordem=len(e['tipos'])+1)
            if tm is not None: tp['modelo']=str(int(tm))
            e['tipos'].append(tp)
        out=[]
        for i,e in enumerate(g.values(),1): e['ordem']=i; out.append(e)
        return out
    if rota==30: return [dict(valor=v,inicioVigencia=i,**({'fimVigencia':f} if f else {})) for v,i,f in q('select RCGO_VALOR,RCGO_INICIO_VIGENCIA,RCGO_FIM_VIGENCIA from REDUTOR_COMPRA_GOVERNAMENTAL order by RCGO_INICIO_VIGENCIA')]
    if rota==31: return [dict(valor=v,inicioVigencia=i,**({'fimVigencia':f} if f else {})) for v,i,f in q('select TCEG_VALOR,TCEG_INICIO_VIGENCIA,TCEG_FIM_VIGENCIA from TRANSFERENCIA_CBS_ENTE_GOV order by TCEG_INICIO_VIGENCIA')]
res=[]
for nome,x in cases.items():
    r=x['rota']
    if r not in (1,2,3,4,5,19,21,27,30,31) or x['res']['status']!=200: continue
    if r in(3,4) and any(k=='siglaDfe' for k,_ in x['q']): continue
    if r==27 and (not x['q'] or dict(x['q']).get('data')==''): continue
    if r in(2,) and dict(x['q'])['siglaUf']!=dict(x['q'])['siglaUf'].upper() : pass
    e=exp(r,x); j=json.loads(x['res']['body'])
    ok=e==j
    # ordem: mesmo conjunto?
    same_set=sorted(map(json.dumps,e,),key=str)==sorted(map(json.dumps,j),key=str) if isinstance(j,list) and isinstance(e,list) else None
    res.append((r,nome,ok,same_set,len(j) if isinstance(j,list) else '-',len(e)))
for t in res: print(t)
print('batem',sum(t[2] for t in res),'de',len(res))
