#!/usr/bin/env node
// Gera a lista de casos de corpus/simples (entradas apenas). Uso: node gerar-casos.js <saida casos.json>
// Não escreve nada em corpus/. As entradas vêm do doc docs/regras-simples-nacional.md e do banco de referência V0073.
const fs = require('fs');
const out = process.argv[2];

const API = '/api/calculadora';
const CL = `${API}/observabilidade/simples-nacional`;
const NA = `${CL}/nao-assistido`;
const ER = `${CL}/erros`;
const AT = `${API}/simples-nacional/atividades`;
const SLUG = { [CL]: 'classico', [NA]: 'nao-assistido', [ER]: 'erros', [AT]: 'atividades' };

const casos = [];
let seq = 0;
const slugRota = (r) => SLUG[r] || (r.startsWith(AT + '/') ? 'atividade-codigo' : r.replace(/[^a-z0-9]+/gi, '-').replace(/^-|-$/g, '').toLowerCase().slice(0, 30));
function add(grupo, slug, ramo, o) {
  seq++;
  const metodo = o.metodo || (o.rota && o.corpo === undefined && o.obj === undefined ? 'GET' : 'POST');
  let corpo = o.corpo;
  if (o.obj !== undefined) corpo = JSON.stringify(o.obj);
  const nome = `s${String(seq).padStart(3, '0')}__${grupo}__${slug}--${slugRota(o.rota)}`.replace(/[^A-Za-z0-9_.-]+/g, '-');
  const c = { nome, grupo, ramo, metodo, rota: o.rota, query: o.query || '', corpo: corpo || '', ct: o.ct === undefined ? (metodo === 'GET' ? null : 'application/json') : o.ct, latin1: !!o.latin1, rep: !!o.rep };
  casos.push(c);
}
const post = (grupo, slug, ramo, rota, obj, o = {}) => add(grupo, slug, ramo, { rota, obj, metodo: 'POST', ...o });
const get = (grupo, slug, ramo, rota, query, o = {}) => add(grupo, slug, ramo, { rota, query, metodo: 'GET', ...o });

// ---------- montadores ----------
const it = (o = {}) => ({ numero: 1, cAtivSN: '01', cClassTrib: '000001', baseCalculo: '1000.00', valorImpostoSeletivo: '0.00', pIBSSN: '1.25', pCBSSN: '2.75', ...o });
const del = (o, ...ks) => { const c = { ...o }; for (const k of ks) delete c[k]; return c; };
const op = (o = {}, itens) => ({ id: 'op-1', versao: '3.0.0', data: '2027-03-15', tpDoc: '55', CRT: '1', itens: itens || [it()], ...o });
const par = (cbs, ibs) => ({ pCBSSN: cbs, pIBSSN: ibs });
const linha = (o = {}) => ({
  fatorR: true, impedimentoSublimite: false,
  anexoI: par('1.1612', '0.0129'), anexoII: par('1.1184', '0.0121'),
  anexoIII: { ...par('2.2154', '0.0257'), semRedistribuicaoISS: par('1.99', '0.0231') },
  anexoIV: { ...par('2.0119', '0.022'), semRedistribuicaoISS: par('1.85', '0.0202') },
  anexoV: par('3.2534', '0.0363'), ...o,
});
const ni = (o = {}, itens) => ({ id: 'op-1', versao: '3.0.0', data: '2027-03-15', tpDoc: '55', CRT: '1', aliquotasEfetivas: linha(), itens: itens || [{ numero: 1, cAtivSN: '01', cClassTrib: '000001', baseCalculo: '1000.00', valorImpostoSeletivo: '0.00' }], ...o });
const nfse = (o = {}, item = {}, lin) => ({ id: 'op-1', versao: '3.0.0', data: '2027-03-15', tpDoc: '91', opSimpNac: '3', regApIBSCBSSN: '1', regApTribSN: '1', aliquotasEfetivas: lin || linha(), itens: [{ numero: 1, cAtivSN: '07', cClassTrib: '000001', baseCalculo: '10000.00', tribISSQN: '1', tpRetISSQN: '1', ...item }], ...o });
const nit = (o = {}) => ({ numero: 1, cAtivSN: '07', cClassTrib: '000001', baseCalculo: '10000.00', tribISSQN: '1', tpRetISSQN: '1', ...o });
const aliq = (cbs, ibs, o = {}) => ({ pCBSSN: cbs, pIBSSN: ibs, ...o });

// cClassTrib por tpRBSN (banco V0073)
const CT = { 0: '410001', 1: '000001', 2: '410008', 3: '410004', 4: '550001', 9: '410005' };
const NCM = '24021000'; // vigente
const NBS = '101011100';

// ===================================================================== CLÁSSICO
const C = CL;
// ---- valores de baseCalculo
const bases = [
  ['0', '0'], ['0-00', '0.00'], ['1-centavo', '0.01'], ['0-50', '0.50'], ['333-33', '333.33'], ['1000', '1000.00'], ['inteiro-sem-casas', '1000'], ['987654-32', '987654.32'],
  ['max-13-inteiros', '9999999999999.99'], ['14-inteiros', '99999999999999.99'], ['3-casas', '1.234'], ['ponto-final', '1000.'], ['ponto-inicial', '.5'],
  ['sinal-mais', '+5'], ['virgula', '1,5'], ['cientifica', '1e3'], ['espacos', ' 007.5 '], ['zeros-esq', '0001000.10'], ['negativo', '-5'], ['negativo-abc', '-abc'],
  ['letras', 'abc'], ['vazio', ''], ['so-espaco', '   '], ['nulo', null], ['numero-json', 1000], ['numero-json-frac', 1000.5], ['booleano', true], ['lista', [1000]], ['objeto', { v: 1 }],
  ['sublimite-4800000', '4800000.00'], ['acima-sublimite-3600000', '3600000.01'], ['0-005', '0.005'],
];
for (const [s, v] of bases) post('classico-base', `base-${s}`, 'baseCalculo: formato 13v2, ausência, tipo JSON, trim', C, op({}, [it({ baseCalculo: v })]), { rep: ['333-33', 'letras', 'negativo'].includes(s) });
post('classico-base', 'base-ausente', 'baseCalculo ausente: VSN-001', C, op({}, [del(it(), 'baseCalculo')]));
// arredondamento HALF_EVEN (doc 2, bordas)
for (const [b, p] of [['0.50', '1.00'], ['0.50', '1.50'], ['2.50', '1.00'], ['3.50', '1.00'], ['1.50', '1.00'], ['0.01', '50'], ['7.50', '0.50'], ['160.40', '1.25'], ['160.40', '2.75'], ['950.00', '1.25'], ['950.00', '2.75']])
  post('classico-arredondamento', `base-${b}-aliq-${p}`, 'HALF_EVEN no valor por tributo (2 casas)', C, op({}, [it({ baseCalculo: b, pIBSSN: p, pCBSSN: p })]));
post('classico-arredondamento', 'vetor-987654-32', 'vetor dourado: todas as casas da alíquota entram na conta', C,
  op({}, [it({ baseCalculo: '987654.32', pIBSSN: '0.01867380622521988789135487', pCBSSN: '1.6839379378389463610262954' })]));
post('classico-arredondamento', 'vetor-is-950-50', 'vIS não compõe a receita; totalItem soma IS', C, op({}, [it({ baseCalculo: '950.00', valorImpostoSeletivo: '50.00' })]));
post('classico-arredondamento', 'vetor-tres-itens', 'totais somam valores já arredondados', C, op({}, [it({ numero: 1, baseCalculo: '160.40' }), it({ numero: 2, baseCalculo: '160.40' }), it({ numero: 3, baseCalculo: '100.01' })]));
post('classico-arredondamento', 'aliquota-exibida-5-casas-a', 'alíquota de saída arredonda a 4 casas HALF_EVEN', C, op({}, [it({ pIBSSN: '0.12345', pCBSSN: '0.12355' })]));
post('classico-arredondamento', 'aliquota-999-repetido', 'alíquota 999,99.. sai 1000.00 e memória 1.000,00%', C, op({}, [it({ pIBSSN: '999.9999999999999999999999999999999999', pCBSSN: '999.9999999999999999999999999999999999' })]));

// ---- alíquotas
const aliqs = [
  ['zero', '0'], ['zero-00', '0.00'], ['100', '100'], ['1000-4-int', '1000'], ['34-casas', '1.1234567890123456789012345678901234'], ['35-casas', '1.12345678901234567890123456789012345'],
  ['negativa', '-1'], ['letras', 'abc'], ['virgula', '1,5'], ['cientifica', '1e1'], ['espacos', ' 2.75 '], ['vazia', ''], ['nula', null], ['numero-json', 2.75], ['ponto-final', '1.'], ['3-int', '999'],
];
for (const [s, v] of aliqs) post('classico-aliquota', `pcbs-${s}`, 'pCBSSN: formato 3.34, negativa, ausente quando exigida (VSN-004/005)', C, op({}, [it({ pCBSSN: v })]));
for (const [s, v] of [['zero', '0'], ['negativa', '-1'], ['letras', 'abc'], ['nula', null], ['34-casas', '0.0123456789012345678901234567890123']])
  post('classico-aliquota', `pibs-${s}`, 'pIBSSN: formato 3.34, ausente quando exigida (VSN-006/007)', C, op({}, [it({ pIBSSN: v })]));
post('classico-aliquota', 'ambas-ausentes', 'alíquotas ausentes com tpRBSN 1: VSN-004 e VSN-006', C, op({}, [del(it(), 'pIBSSN', 'pCBSSN')]));
post('classico-aliquota', 'is-ausente', 'valorImpostoSeletivo ausente no clássico: VSN-003', C, op({}, [del(it(), 'valorImpostoSeletivo')]));
for (const [s, v] of [['negativo', '-5'], ['3-casas', '1.234'], ['letras', 'abc'], ['vazio', ''], ['50', '50.00'], ['grande', '9999999999999.99']])
  post('classico-aliquota', `is-${s}`, 'valorImpostoSeletivo: formato 13v2 e valor', C, op({}, [it({ valorImpostoSeletivo: v })]));
post('classico-aliquota', 'tres-erros-item', 'vIS -5, pCBS abc, pIBS -1: VSN-003/005/007 em ordem', C, op({}, [it({ valorImpostoSeletivo: '-5', pCBSSN: 'abc', pIBSSN: '-1' })]));

// ---- tpRBSN (todos) x CRT
const REG = [['crt1', { CRT: '1' }], ['crt2', { CRT: '2' }], ['crt3-reg2', { CRT: '3', tpRegimeIBSCBS: '2' }]];
for (const t of [0, 1, 2, 3, 4, 9]) {
  const extra = t === 4 ? { ncm: NCM } : {};
  for (const [rs, ro] of REG)
    post('classico-tprbsn', `tprbsn-${t}-${rs}`, `tpRBSN ${t}: fator/pendente/regime ${rs} (tabela 8.1, 8.2)`, C, op(ro, [it({ cClassTrib: CT[t], ...extra })]), { rep: t === 4 && rs === 'crt1' });
  post('classico-tprbsn', `tprbsn-${t}-sem-aliquotas`, `tpRBSN ${t} sem alíquotas informadas`, C, op({}, [del(it({ cClassTrib: CT[t], ...extra }), 'pIBSSN', 'pCBSSN')]));
}
post('classico-tprbsn', 'tprbsn-4-sem-ncm', 'cClassTrib 550001 exige NCM: sem NCM', C, op({}, [it({ cClassTrib: '550001' })]));
post('classico-tprbsn', 'tprbsn-0-atividade-90', 'atividade 90 com tpRBSN 0 calcula tudo zero', C, op({}, [it({ cAtivSN: '90', cClassTrib: '410001' })]));
post('classico-tprbsn', 'tprbsn-1-atividade-90', 'VSN-023: atividade 90 com tpRBSN 1', C, op({}, [it({ cAtivSN: '90' })]));
post('classico-tprbsn', 'tprbsn-9-atividade-90', 'atividade 90 com tpRBSN 9 (não vedado)', C, op({}, [it({ cAtivSN: '90', cClassTrib: '410005' })]));
post('classico-tprbsn', 'tprbsn-3-atividade-90', 'VSN-023: atividade 90 com tpRBSN 3', C, op({}, [it({ cAtivSN: '90', cClassTrib: '410004' })]));
post('classico-tprbsn', 'tprbsn-2-atividade-90', 'VSN-023: atividade 90 com tpRBSN 2', C, op({}, [it({ cAtivSN: '90', cClassTrib: '410008' })]));
post('classico-tprbsn', 'tprbsn-4-atividade-90', 'VSN-023: atividade 90 com tpRBSN 4', C, op({}, [it({ cAtivSN: '90', cClassTrib: '550001', ncm: NCM })]));

// ---- cClassTrib
for (const [s, v] of [['vazio', ''], ['nulo', null], ['desconhecido', '999999'], ['espacos', ' 000001 '], ['curto', '1'], ['letras', 'abcdef'], ['7-digitos', '0000010'], ['numero-json', 1], ['tpdoc-incompativel-200019', '200019'], ['so-91-010001', '010001'], ['so-91-200021', '200021'], ['0-3-dig', '001']])
  post('classico-cclasstrib', `cclass-${s}`, 'cClassTrib: VSN-020/021/022 e trim', C, op({}, [it({ cClassTrib: v })]));
post('classico-cclasstrib', 'cclass-ausente', 'cClassTrib ausente: VSN-020', C, op({}, [del(it(), 'cClassTrib')]));
for (const c of ['620001', '620002', '620006', '620007', '800001', '800002', '810001', '811001', '811003', '830001', '221002', '221004', '220001', '550023'])
  post('classico-cclasstrib', `nao-implementado-${c}`, 'VSN-027 NAO_IMPLEMENTADO (TRTR_IN_POSSUI_AJUSTE)', C, op({}, [it({ cClassTrib: c })]));
post('classico-cclasstrib', 'nao-implementado-numero-nulo', 'NAO_IMPLEMENTADO com numero nulo: VSN-010 antes', C, op({}, [del(it({ cClassTrib: '620001' }), 'numero')]));
post('classico-cclasstrib', 'nao-implementado-e-valido', 'item NAO_IMPLEMENTADO misturado com itens válidos: totais', C, op({}, [it({ numero: 1 }), it({ numero: 2, cClassTrib: '620001' }), it({ numero: 3, baseCalculo: '50.00' })]));

// ---- escopo: CRT / tpRegimeIBSCBS / tpDoc / data
const crts = [['1', null], ['2', null], ['3', null], ['3', '2'], ['3', '1'], ['4', null], ['4', '1'], ['4', '2'], ['1', '1'], ['1', '2'], ['2', '1'], ['2', '2'], ['1', '3'], ['5', null], ['0', null], ['abc', null], ['', null], [' 1 ', null], ['01', null], ['1.0', null], [null, null], ['1', ''], ['1', ' '], ['1', 'abc'], ['3', '3'], ['4', '3']];
for (const [c, r] of crts) {
  const o = { CRT: c }; if (r !== null) o.tpRegimeIBSCBS = r;
  post('classico-escopo', `crt-${String(c).replace(/\W/g, '_') || 'vazio'}-reg-${r === null ? 'nulo' : String(r).replace(/\W/g, '_') || 'vazio'}`, 'CRT x tpRegimeIBSCBS: VSN-016/017/018/019 e regimes', C, op(o), { rep: c === '4' && r === '2' });
}
post('classico-escopo', 'crt-ausente', 'CRT ausente: VSN-016', C, del(op(), 'CRT'));
for (const t of ['55', '65', '57', '67', '63', '93', '62', '91', '77', '94', '95', '96', '97', '83', '66', '75', '76', '92', '0', '056', ' 55 ', '55.0', 'abc', '', ' ', '999', '-55'])
  post('classico-tpdoc', `tpdoc-${t.replace(/\W/g, '_') || 'vazio'}`, 'tpDoc: suportado, sem tratamento, não suportado, não numérico (VSN-014/015)', C, op({ tpDoc: t }));
post('classico-tpdoc', 'tpdoc-ausente', 'tpDoc ausente: VSN-014', C, del(op(), 'tpDoc'));
post('classico-tpdoc', 'tpdoc-nulo', 'tpDoc nulo: VSN-014', C, op({ tpDoc: null }));
post('classico-tpdoc', 'tpdoc-numerico-json', 'tpDoc como número JSON (coerção)', C, op({ tpDoc: 55 }));
post('classico-tpdoc', 'tpdoc-abc-data-invalida', 'tpDoc não numérico com data inválida', C, op({ tpDoc: 'abc', data: '2027-02-30' }));
post('classico-tpdoc', 'tpdoc-77-data-invalida', 'tpDoc sem tratamento com data inválida: checagem de vigência omitida', C, op({ tpDoc: '77', data: 'x' }));
post('classico-tpdoc', 'tpdoc-55-2026', 'tpDoc 55 antes da vigência (2026-12-31): VSN-015', C, op({ data: '2026-12-31' }));
for (const [t, a] of [['55', '01'], ['65', '02'], ['57', '05'], ['67', '05'], ['63', '05'], ['93', '05'], ['62', '06'], ['91', '07'], ['55', '90'], ['65', '90'], ['57', '90'], ['67', '90'], ['63', '90'], ['93', '90'], ['62', '90'], ['91', '90']])
  post('classico-tpdoc', `tpdoc-${t}-ativ-${a}`, 'vínculo tpDoc x atividade (29 vínculos)', C, op({ tpDoc: t }, [it({ cAtivSN: a, cClassTrib: a === '90' ? '410001' : '000001' })]));
const datas = ['2026-12-31', '2027-01-01', '2027-02-30', '2027-13-01', '15/03/2027', '2027-3-5', '20270315', '', ' ', null, ' 2027-03-15 ', '2027-03-15T10:00:00-03:00', '1999-01-01', '2027-12-31', '2028-12-31', '2099-12-31', '9999-12-31', '0000-01-01', 'abc', '2024-02-29', '2027-02-29'];
for (const d of datas)
  post('classico-data', `data-${d === null ? 'nula' : d.replace(/\W/g, '_') || 'vazia'}`, 'data do fato gerador: VSN-012 e vigência por data', C, op({ data: d }));
post('classico-data', 'data-ausente', 'data ausente: VSN-012', C, del(op(), 'data'));
post('classico-data', 'id-versao-ausentes', 'id e versao ausentes: VSN-013 x2', C, del(del(op(), 'id'), 'versao'));
post('classico-data', 'id-vazio', 'id em branco: VSN-013', C, op({ id: '   ' }));
post('classico-data', 'id-numerico', 'id como número JSON', C, op({ id: 1, versao: 3 }));
post('classico-data', 'id-enorme', 'id com 5000 caracteres', C, op({ id: 'x'.repeat(5000) }));
post('classico-data', 'id-unicode', 'id com unicode e aspas', C, op({ id: 'op-ç-😀-"q"\\n' }));

// ---- atividades x anexos
const ativTpDoc = { '01': '55', '02': '55', '03': '55', '04': '55', '05': '57', '06': '62', '07': '91', '08': '91', '09': '91', '10': '91', '11': '91', '12': '91', '13': '91', '14': '91', '90': '55' };
for (const a of Object.keys(ativTpDoc))
  post('classico-atividade', `ativ-${a}`, `cAtivSN ${a} no documento admissível (anexo da tabela 8.6)`, C, op({ tpDoc: ativTpDoc[a] }, [it({ cAtivSN: a, cClassTrib: a === '90' ? '410001' : '000001' })]), { rep: a === '09' });
for (const a of ['01', '05', '07', '13']) post('classico-atividade', `ativ-${a}-em-55`, 'atividade inadmissível no documento: CATIVSN_INADMISSIVEL_NO_DOCUMENTO', C, op({ tpDoc: a === '01' ? '65' : '55' }, [it({ cAtivSN: a })]));
for (const [s, v] of [['1-sem-zero', '1'], ['9-sem-zero', '9'], ['77', '77'], ['vazio', ''], ['nulo', null], ['espacos', ' 01 '], ['letras', 'AB'], ['00', '00'], ['100', '100'], ['numero-json', 1], ['91', '91']])
  post('classico-atividade', `ativ-${s}`, 'cAtivSN: normalização (clássico só trim), desconhecido, ausente', C, op({}, [it({ cAtivSN: v })]));
post('classico-atividade', 'ativ-ausente', 'cAtivSN ausente: CATIVSN_AUSENTE', C, op({}, [del(it(), 'cAtivSN')]));
post('classico-atividade', 'ativ-invalida-aliq-invalida', 'cAtivSN inválido com alíquota em formato inválido: erro de formato vence', C, op({}, [it({ cAtivSN: '77', pCBSSN: 'abc' })]));
post('classico-atividade', 'ativ-invalida-sem-aliquota', 'cAtivSN inválido sem alíquotas: NAO_CALCULADO sem erro de alíquota', C, op({}, [del(it({ cAtivSN: '77' }), 'pIBSSN', 'pCBSSN')]));

// ---- compra governamental
const entes = ['1', '2', '3', '4', '0', '5', 'abc', '', ' 2 ', '02', '-1'];
for (const e of entes) post('classico-compragov', `ente-${e.replace(/\W/g, '_') || 'vazio'}`, 'tpEnteGov: domínio 1..4 (VSN-024) e deslocamento CBS/IBS', C, op({ tpEnteGov: e }, [it({ baseCalculo: '1000.00' })]));
post('classico-compragov', 'ente-numerico-json', 'tpEnteGov número JSON', C, op({ tpEnteGov: 2 }));
for (const d of ['2027-01-01', '2028-12-31', '2029-01-01', '2029-06-01', '2030-01-01', '2031-07-01', '2032-12-31', '2033-01-01', '2033-03-03', '2040-01-01', '2099-12-31'])
  post('classico-compragov', `ente2-${d}`, 'fator de transição por ano (0.00, 0.10, ..., 1.00) com ente 2', C, op({ tpEnteGov: '2', data: d }, [it({ baseCalculo: '1000.00' })]), { rep: d === '2029-06-01' });
for (const d of ['2027-03-15', '2029-06-01', '2033-03-03']) post('classico-compragov', `ente1-${d}`, 'União: pCBS = pCBS + pIBS, pIBS = 0 (não usa tabela)', C, op({ tpEnteGov: '1', data: d }));
for (const d of ['2030-01-01', '2033-03-03']) { post('classico-compragov', `ente3-${d}`, 'DF usa fator de transição', C, op({ tpEnteGov: '3', data: d })); post('classico-compragov', `ente4-${d}`, 'Município usa fator de transição', C, op({ tpEnteGov: '4', data: d })); }
post('classico-compragov', 'ente2-crt2-2033', 'CRT 2 com ente 2 e f=1.00: pCBS 0.00', C, op({ CRT: '2', tpEnteGov: '2', data: '2033-03-03' }));
post('classico-compragov', 'ente2-crt2-2029', 'CRT 2 (sem IBS) com ente 2 em 2029', C, op({ CRT: '2', tpEnteGov: '2', data: '2029-06-01' }));
post('classico-compragov', 'ente2-vetor-987654', 'ente 2 em 2029-06-01 com alíquotas de 25 casas (doc 6.2)', C, op({ tpEnteGov: '2', data: '2029-06-01' }, [it({ baseCalculo: '987654.32', pIBSSN: '0.01867380622521988789135487', pCBSSN: '1.6839379378389463610262954' })]));
post('classico-compragov', 'ente1-vetor-987654', 'ente 1 em 2029-06-01 com alíquotas de 25 casas', C, op({ tpEnteGov: '1', data: '2029-06-01' }, [it({ baseCalculo: '987654.32', pIBSSN: '0.01867380622521988789135487', pCBSSN: '1.6839379378389463610262954' })]));
post('classico-compragov', 'ente2-so-pcbs', 'ente 2 com só pCBSSN (pIBS ausente tpRBSN 0)', C, op({ tpEnteGov: '2', data: '2029-06-01' }, [del(it({ cClassTrib: '410001' }), 'pIBSSN')]));
post('classico-compragov', 'ente2-sem-aliquotas-tprbsn0', 'ente 2 sem alíquotas e tpRBSN 0: nada muda', C, op({ tpEnteGov: '2', data: '2029-06-01' }, [del(it({ cClassTrib: '410001' }), 'pIBSSN', 'pCBSSN')]));
post('classico-compragov', 'ente2-tprbsn4-pendente', 'ente 2 com tpRBSN 4 (pend/susp)', C, op({ tpEnteGov: '2', data: '2029-06-01' }, [it({ cClassTrib: '550001', ncm: NCM })]));
post('classico-compragov', 'ente-invalido-data-2026', 'tpEnteGov inválido e data pré-vigência', C, op({ tpEnteGov: '9', data: '2026-12-31' }));

// ---- NCM / NBS
const nom = [
  ['ncm-valido', { ncm: NCM }], ['ncm-valido-alias-maiusc', { NCM: NCM }], ['nbs-valido', { nbs: NBS }], ['nbs-valido-alias-maiusc', { NBS: NBS }], ['ambos', { ncm: NCM, nbs: NBS }],
  ['ncm-7', { ncm: '2402100' }], ['ncm-9', { ncm: '240210000' }], ['ncm-letras', { ncm: '2402100A' }], ['ncm-inexistente', { ncm: '99999999' }], ['ncm-com-pontos', { ncm: '2402.10.00' }], ['ncm-espaco', { ncm: '24021000 ' }],
  ['nbs-8', { nbs: '10101110' }], ['nbs-10', { nbs: '1010111000' }], ['nbs-letras', { nbs: '10101110A' }], ['nbs-inexistente', { nbs: '999999999' }], ['nbs-com-pontos', { nbs: '1.0101.11.00' }],
  ['ncm-zero-00', { ncm: '00' }], ['ncm-zero-8', { ncm: '00000000' }], ['ncm-vazio', { ncm: '' }], ['nbs-vazio', { nbs: '' }], ['ncm-nulo', { ncm: null }], ['ncm-numero-json', { ncm: 24021000 }], ['ncm-inicio-zero', { ncm: '01012100' }], ['ncm-capitulo-2', { ncm: '24' }],
];
for (const [s, o] of nom) post('classico-nomenclatura', s, 'validarEstrutural: VSN-041/049/050/051 e formato', C, op({}, [it(o)]));
for (const [t, c, n] of [['55', '200002', { ncm: NCM }], ['55', '200002', {}], ['55', '200002', { nbs: NBS }], ['91', '200021', { nbs: NBS }], ['91', '200021', {}], ['91', '200021', { ncm: NCM }], ['55', '200038', { ncm: '31010000' }], ['91', '200038', { nbs: '114109000' }], ['55', '200038', { ncm: NCM }], ['55', '200038', {}]])
  post('classico-nomenclatura', `cclass-${c}-tpdoc-${t}-${Object.keys(n).join('_') || 'sem'}`, 'validarPorClassificacao: obrigatoriedade/aplicabilidade por classificação', C, op({ tpDoc: t }, [it({ cClassTrib: c, cAtivSN: t === '91' ? '07' : '01', ...n })]));
post('classico-nomenclatura', 'nbs-nfse-410001', 'cClassTrib 410001 (NBS ou NCM) com NBS na NFS-e', C, op({ tpDoc: '91' }, [it({ cAtivSN: '07', cClassTrib: '410001', nbs: NBS })]));
post('classico-nomenclatura', 'ncm-zero-nfe-permitido', 'NCM 00000000 em NF-e (permiteNcmZero) vira nulo', C, op({}, [it({ ncm: '00000000', cClassTrib: '200002' })]));
post('classico-nomenclatura', 'ncm-zero-nfse-nao-permitido', 'NCM 00000000 em NFS-e (não permite zero)', C, op({ tpDoc: '91' }, [it({ cAtivSN: '07', ncm: '00000000' })]));

// ---- itens múltiplos e estrutura de itens
post('classico-itens', 'dois-itens', 'itens múltiplos: totais', C, op({}, [it({ numero: 1 }), it({ numero: 2, baseCalculo: '333.33' })]));
post('classico-itens', 'ordem-invertida', 'objetos reordenado por nObj', C, op({}, [it({ numero: 3 }), it({ numero: 1, baseCalculo: '10.00' }), it({ numero: 2, baseCalculo: '20.00' })]));
post('classico-itens', 'numeros-repetidos', 'numero repetido: ordenação estável', C, op({}, [it({ numero: 1 }), it({ numero: 1, baseCalculo: '20.00' })]));
post('classico-itens', 'numero-nulo-misto', 'numero nulo ordenado primeiro; nObj = index+1 em erro', C, op({}, [it({ numero: 2 }), del(it(), 'numero')]));
for (const [s, v] of [['zero', 0], ['negativo', -1], ['string', '1'], ['string-letras', 'a'], ['decimal', 1.5], ['grande', 2147483648], ['nulo', null], ['booleano', true]])
  post('classico-itens', `numero-${s}`, 'numero (Integer): coerção e tipos', C, op({}, [it({ numero: v })]));
post('classico-itens', 'itens-vazio', 'itens []: VSN-011', C, op({}, []));
post('classico-itens', 'itens-nulo', 'itens null: VSN-011', C, op({ itens: null }));
post('classico-itens', 'itens-ausente', 'itens ausente: VSN-011', C, del(op(), 'itens'));
post('classico-itens', 'itens-objeto', 'itens como objeto: 400', C, op({ itens: { numero: 1 } }));
post('classico-itens', 'itens-string', 'itens como string: 400', C, op({ itens: 'abc' }));
post('classico-itens', 'itens-numeros', 'itens com elementos escalares: 400', C, op({ itens: [1, 2] }));
post('classico-itens', 'item-null', 'elemento null em itens: 500 (NPE)', C, op({ itens: [it(), null, it({ numero: 3 })] }));
post('classico-itens', 'item-vazio', 'item {}: VSN-010/001/003/020', C, op({ itens: [{}] }));
post('classico-itens', 'item-campos-desconhecidos', 'campos desconhecidos ignorados', C, op({ foo: 1 }, [it({ extra: 'x', numeroX: 9 })]));
post('classico-itens', 'item-erro-e-ok', 'item com erro e item válido: 200 com INCONSISTENCIA_ENTRADA e CALCULADO', C, op({}, [it({ numero: 1 }), it({ numero: 2, baseCalculo: 'abc' })]));
post('classico-itens', 'item-inadmissivel-e-ok', 'NAO_CALCULADO + CALCULADO: totais só somam o que calcula', C, op({}, [it({ numero: 1 }), it({ numero: 2, cAtivSN: '77' })]));
post('classico-itens', 'itens-50', '50 itens (ordem preservada com threads)', C, op({}, Array.from({ length: 50 }, (_, i) => it({ numero: 50 - i, baseCalculo: `${i + 1}.${String((i * 7) % 100).padStart(2, '0')}` }))));
post('classico-itens', 'itens-300', '300 itens', C, op({}, Array.from({ length: 300 }, (_, i) => it({ numero: i + 1, baseCalculo: `${(i % 17) + 1}.5` }))));
post('classico-itens', 'todos-erros', 'item com todos os erros possíveis acumulados', C, op({}, [{ numero: null, cClassTrib: 'zzz', baseCalculo: '-1', valorImpostoSeletivo: 'x', pIBSSN: 'y', pCBSSN: 'z', ncm: '1', nbs: '2' }]));
post('classico-itens', 'erro-global-e-item', 'erro global (data) mais item inválido: só o global', C, op({ data: 'x' }, [it({ baseCalculo: 'abc' })]));
post('classico-itens', 'dois-itens-ncm-nbs-cruzados', 'ncm e nbs no mesmo item', C, op({}, [it({ numero: 1, ncm: NCM, nbs: NBS }), it({ numero: 2, ncm: NCM })]));

// ---- estrutura HTTP clássico
const S = (rota, slug, ramo, corpo, ct, o = {}) => add('http-estrutura', slug, ramo, { rota, corpo, ct, metodo: o.metodo || 'POST', latin1: o.latin1, rep: o.rep });
for (const rota of [C, NA]) {
  const js = JSON.stringify(op());
  S(rota, 'corpo-vazio', 'POST sem corpo: 400 mensagem incompreensível', '', 'application/json');
  S(rota, 'corpo-vazio-sem-ct', 'POST sem corpo e sem Content-Type: 415', '', null);
  S(rota, 'ct-text-plain', 'Content-Type text/plain: 415', js, 'text/plain');
  S(rota, 'ct-xml', 'Content-Type application/xml: 415', js, 'application/xml');
  S(rota, 'ct-form', 'Content-Type x-www-form-urlencoded: 415', 'id=1', 'application/x-www-form-urlencoded');
  S(rota, 'ct-sem', 'sem Content-Type com JSON: 415', js, null);
  S(rota, 'ct-charset-utf8', 'application/json; charset=UTF-8', js, 'application/json; charset=UTF-8');
  S(rota, 'ct-charset-latin1', 'application/json; charset=ISO-8859-1 com acentos', JSON.stringify(op({ id: 'opção' })), 'application/json; charset=ISO-8859-1', { latin1: true });
  S(rota, 'ct-json-maiusculo', 'Content-Type APPLICATION/JSON (case-insensitive)', js, 'APPLICATION/JSON');
  S(rota, 'ct-problem-json', 'Content-Type application/problem+json', js, 'application/problem+json');
  S(rota, 'ct-vnd-json', 'Content-Type application/vnd.api+json', js, 'application/vnd.api+json');
  S(rota, 'ct-star-json', 'Content-Type application/*+json', js, 'application/*+json');
  S(rota, 'json-truncado', 'JSON truncado: 400', '{"id":', 'application/json');
  S(rota, 'json-invalido-virgula', 'JSON com vírgula final: 400', '{"id":"1",}', 'application/json');
  S(rota, 'json-aspas-simples', "JSON com aspas simples: 400", "{'id':'1'}", 'application/json');
  S(rota, 'json-comentario', 'JSON com comentário: 400', '{/*c*/"id":"1"}', 'application/json');
  S(rota, 'json-array-vazio', 'corpo []: 400', '[]', 'application/json');
  S(rota, 'json-array-op', 'array de operações: 400', `[${js}]`, 'application/json');
  S(rota, 'json-null', 'corpo null', 'null', 'application/json');
  S(rota, 'json-string', 'corpo string JSON', '"abc"', 'application/json');
  S(rota, 'json-numero', 'corpo número JSON', '1', 'application/json');
  S(rota, 'json-booleano', 'corpo true', 'true', 'application/json');
  S(rota, 'json-objeto-vazio', 'corpo {}: todos os erros globais', '{}', 'application/json');
  S(rota, 'json-lixo-apos', 'JSON válido seguido de lixo', js + 'xx', 'application/json');
  S(rota, 'json-dois-objetos', 'dois objetos concatenados', js + js, 'application/json');
  S(rota, 'json-chave-duplicada', 'chave duplicada (última vale?)', '{"id":"a","id":"b","versao":"1","data":"2027-03-15","tpDoc":"55","CRT":"1","itens":[]}', 'application/json');
  S(rota, 'json-bom', 'JSON com BOM UTF-8', '\uFEFF' + js, 'application/json');
  S(rota, 'json-utf8-invalido', 'bytes UTF-8 inválidos em string', '{"id":"\xff\xfe","versao":"1"}', 'application/json', { latin1: true });
  S(rota, 'json-espacos', 'JSON com espaços e quebras de linha', JSON.stringify(op(), null, 4) + '\n\n', 'application/json');
  S(rota, 'json-profundo', 'aninhamento profundo (500 níveis)', '{"a":'.repeat(500) + '1' + '}'.repeat(500), 'application/json');
  S(rota, 'json-campo-minusculo-crt', 'campo crt minúsculo ignorado', JSON.stringify(del({ ...op(), crt: '1' }, 'CRT')), 'application/json');
  S(rota, 'json-nan', 'valor NaN no JSON', '{"id":NaN}', 'application/json');
  S(rota, 'json-numero-grande', 'número JSON gigante em campo texto', `{"id":"1","versao":"1","data":"2027-03-15","tpDoc":"55","CRT":1e400,"itens":[]}`, 'application/json');
  for (const m of ['GET', 'PUT', 'DELETE', 'PATCH', 'OPTIONS'])
    add('http-estrutura', `metodo-${m.toLowerCase()}`, `método ${m} na rota de cálculo: 405 e cabeçalho Allow`, { rota, metodo: m, corpo: m === 'GET' || m === 'DELETE' || m === 'OPTIONS' ? '' : js, ct: m === 'GET' || m === 'DELETE' || m === 'OPTIONS' ? null : 'application/json' });
}
add('http-estrutura', 'rota-barra-final', 'barra final na rota clássica', { rota: C + '/', metodo: 'POST', obj: op() });
add('http-estrutura', 'rota-maiuscula', 'rota com maiúsculas (case-sensitive)', { rota: API + '/observabilidade/Simples-Nacional', metodo: 'POST', obj: op() });
add('http-estrutura', 'rota-sem-api', 'sem o context-path /api: 404', { rota: '/calculadora/observabilidade/simples-nacional', metodo: 'POST', obj: op() });
add('http-estrutura', 'rota-inexistente-post', 'POST em rota inexistente', { rota: C + '/xyz', metodo: 'POST', obj: op() });
add('http-estrutura', 'query-na-rota', 'query string ignorada no POST', { rota: C, query: 'x=1&CRT=2', metodo: 'POST', obj: op() });
add('http-estrutura', 'rota-assistido', 'rota /assistido não existe: 404', { rota: CL + '/assistido', metodo: 'POST', obj: op() });
add('http-estrutura', 'rota-regime-geral', 'rota do regime regular no serviço do Simples: 404', { rota: API + '/regime-geral', metodo: 'POST', obj: op() });

// ===================================================================== NÃO ASSISTIDO
const N = NA;
// ---- família CRT
for (const [c, r] of [['1', null], ['2', null], ['3', '2'], ['1', '1'], ['2', '1'], ['3', null], ['4', null], ['4', '1'], ['4', '2'], ['1', '2'], ['2', '2'], ['3', '1'], ['5', null], [null, null], ['abc', null], ['1', '3']]) {
  const o = {}; if (c !== null) o.CRT = c; else o.CRT = undefined; if (r !== null) o.tpRegimeIBSCBS = r;
  post('na-crt', `crt-${String(c).replace(/\W/g, '_')}-reg-${r === null ? 'nulo' : r}`, 'CRT x tpRegimeIBSCBS no nao-assistido: regime (SN_PLENO/SUBLIMITE/PENDENTE/SOMENTE_RECEITA) e erros', N, ni(o), { rep: c === '1' && r === '1' });
}
for (const t of ['55', '65', '57', '67', '63', '93', '62', '77', '94', '95', '96', '97', '83', '66', 'abc', '', '2999'])
  post('na-tpdoc', `tpdoc-${t || 'vazio'}`, 'tpDoc na família CRT: habilitação por documento', N, ni({ tpDoc: t }));
post('na-tpdoc', 'tpdoc-ausente', 'tpDoc ausente: VSN-014', N, del(ni(), 'tpDoc'));
post('na-tpdoc', 'tpdoc-55-2026', 'tpDoc 55 antes de 2027: VSN-015', N, ni({ data: '2026-12-31' }));
post('na-tpdoc', 'tpdoc-abc-data-invalida', 'tpDoc não numérico com data inválida', N, ni({ tpDoc: 'abc', data: '2027-02-30' }));
post('na-tpdoc', 'tpdoc-77-data-invalida', 'tpDoc sem tratamento com data inválida', N, ni({ tpDoc: '77', data: 'x' }));
post('na-tpdoc', 'corpo-vazio-objeto', '{} no nao-assistido: ordem dos erros globais (tpDoc após itens)', N, {});
post('na-tpdoc', 'erros-globais-todos', 'id/versão/data/tpEnteGov/itens/tpDoc acumulados', N, { data: '2027-02-30', tpDoc: 'abc', tpEnteGov: '7', itens: [] });
for (const d of ['2026-12-31', '2027-01-01', '15/03/2027', '', null, '2027-02-30'])
  post('na-tpdoc', `data-${d === null ? 'nula' : d.replace(/\W/g, '_') || 'vazia'}`, 'data no nao-assistido', N, ni({ data: d }));
// campos do outro vocabulário
post('na-vocabulario', 'crt-com-opsimpnac', 'família CRT com opSimpNac/regAp*: VSN-033', N, ni({ opSimpNac: '3', regApIBSCBSSN: '1', regApTribSN: '1' }));
post('na-vocabulario', 'crt-com-opsimpnac-so', 'família CRT só com opSimpNac: VSN-033', N, ni({ opSimpNac: '3' }));
post('na-vocabulario', 'nfse-com-crt', 'NFS-e com CRT: VSN-033', N, nfse({ CRT: '1' }));
post('na-vocabulario', 'nfse-com-tpregime', 'NFS-e com tpRegimeIBSCBS: VSN-033', N, nfse({ tpRegimeIBSCBS: '2' }));
post('na-vocabulario', 'nfse-crt-tpregime-opsimpnac-2-itens', 'combinação de erros NFS-e (doc 11.6): VSN-033, 031, 032, 034', N, nfse({ CRT: '1', regApIBSCBSSN: undefined, regApTribSN: undefined, itens: [nit(), nit({ numero: 2 })] }));
// aliquotasEfetivas
post('na-aliquotas', 'sem-aliquotas-efetivas', 'aliquotasEfetivas ausente: VSN-039', N, del(ni(), 'aliquotasEfetivas'));
post('na-aliquotas', 'aliquotas-nulas', 'aliquotasEfetivas null: VSN-039', N, ni({ aliquotasEfetivas: null }));
post('na-aliquotas', 'aliquotas-vazias', 'aliquotasEfetivas {}: alíquotas ausentes (VSN-004/006) e fatorR', N, ni({ aliquotasEfetivas: {} }));
post('na-aliquotas', 'aliquotas-string', 'aliquotasEfetivas como string: 400', N, ni({ aliquotasEfetivas: 'abc' }));
post('na-aliquotas', 'aliquotas-array', 'aliquotasEfetivas como array: 400', N, ni({ aliquotasEfetivas: [] }));
post('na-aliquotas', 'sem-aliquotas-somente-receita', 'SOMENTE_RECEITA dispensa aliquotasEfetivas', N, del(ni({ tpRegimeIBSCBS: '1' }), 'aliquotasEfetivas'));
post('na-aliquotas', 'somente-receita-crt2', 'CRT 2 + tpRegime 1: SOMENTE_RECEITA', N, ni({ CRT: '2', tpRegimeIBSCBS: '1' }));
post('na-aliquotas', 'somente-receita-tprbsn-varios', 'SOMENTE_RECEITA com 3 itens de tpRBSN diferentes: total só vRBSNtot', N, ni({ tpRegimeIBSCBS: '1' }, [{ numero: 1, cAtivSN: '01', cClassTrib: '000001', baseCalculo: '100.00', valorImpostoSeletivo: '0.00' }, { numero: 2, cAtivSN: '01', cClassTrib: '410001', baseCalculo: '200.00', valorImpostoSeletivo: '0.00' }, { numero: 3, cAtivSN: '01', cClassTrib: '410005', baseCalculo: '300.00', valorImpostoSeletivo: '0.00' }]));
for (const [s, l] of [
  ['fator-r-nulo', linha({ fatorR: null })], ['fator-r-ausente', del(linha(), 'fatorR')], ['fator-r-false', linha({ fatorR: false })], ['impedimento-true', linha({ impedimentoSublimite: true })],
  ['impedimento-nulo', del(linha(), 'impedimentoSublimite')], ['fator-r-string', linha({ fatorR: 'true' })], ['fator-r-numero', linha({ fatorR: 1 })],
  ['anexoI-sem-ibs', linha({ anexoI: { pCBSSN: '1.1612' } })], ['anexoI-sem-cbs', linha({ anexoI: { pIBSSN: '0.0129' } })], ['anexoI-vazio', linha({ anexoI: {} })], ['anexoI-nulo', linha({ anexoI: null })], ['anexoI-ausente', del(linha(), 'anexoI')],
  ['anexoI-negativo', linha({ anexoI: par('-1', '0.01') })], ['anexoI-letras', linha({ anexoI: par('abc', 'x') })], ['anexoI-35-casas', linha({ anexoI: par('1.12345678901234567890123456789012345', '0.01') })], ['anexoI-numero-json', linha({ anexoI: { pCBSSN: 1.16, pIBSSN: 0.01 } })],
  ['anexoII-letras', linha({ anexoII: par('x', 'y') })], ['anexoIII-letras', linha({ anexoIII: par('x', 'y') })], ['anexoIV-letras', linha({ anexoIV: par('x', 'y') })], ['anexoV-letras', linha({ anexoV: par('x', 'y') })],
  ['anexoIII-sem-letras', linha({ anexoIII: { ...par('2.2154', '0.0257'), semRedistribuicaoISS: par('x', '-1') } })], ['anexoIV-sem-letras', linha({ anexoIV: { ...par('2.0119', '0.022'), semRedistribuicaoISS: par('-2', 'z') } })], ['anexoV-sem-letras', linha({ anexoV: { ...par('3.2534', '0.0363'), semRedistribuicaoISS: par('q', '') } })],
  ['todos-letras', { fatorR: true, anexoI: par('a', 'b'), anexoII: par('c', 'd'), anexoIII: { ...par('e', 'f'), semRedistribuicaoISS: par('g', 'h') }, anexoIV: par('i', 'j'), anexoV: par('k', 'l') }],
  ['anexoVI-desconhecido', { ...linha(), anexoVI: par('1', '1') }], ['campo-desconhecido', { ...linha(), foo: 1 }],
]) post('na-aliquotas', s, 'linha de alíquotas efetivas: fatorR, impedimento, formato por anexo (VSN-005/007)', N, ni({ aliquotasEfetivas: l }), { rep: s === 'anexoI-letras' });

// ---- atividades CRT (anexos I..V) e NFS-e
const crtAtiv = { '01': '55', '02': '55', '03': '55', '04': '55', '05': '57', '06': '62', '90': '55' };
for (const [a, t] of Object.entries(crtAtiv))
  post('na-atividade-crt', `ativ-${a}-doc-${t}`, 'resolução do anexo na família CRT (I, II, III) e atividade 90', N, ni({ tpDoc: t }, [{ numero: 1, cAtivSN: a, cClassTrib: a === '90' ? '410001' : '000001', baseCalculo: '1000.00', valorImpostoSeletivo: '0.00' }]));
post('na-atividade-crt', 'ativ-1-sem-zero', 'cAtivSN "1": completa com zero no nao-assistido', N, ni({}, [{ numero: 1, cAtivSN: '1', cClassTrib: '000001', baseCalculo: '1000.00', valorImpostoSeletivo: '0.00' }]));
post('na-atividade-crt', 'ativ-77', 'atividade desconhecida: ATIVIDADE_DESCONHECIDA', N, ni({}, [{ numero: 1, cAtivSN: '77', cClassTrib: '000001', baseCalculo: '1000.00', valorImpostoSeletivo: '0.00' }]));
post('na-atividade-crt', 'ativ-ausente', 'cAtivSN ausente: CATIVSN_AUSENTE', N, ni({}, [{ numero: 1, cClassTrib: '000001', baseCalculo: '1000.00', valorImpostoSeletivo: '0.00' }]));
post('na-atividade-crt', 'ativ-07-em-55', 'atividade 07 em NF-e: inadmissível', N, ni({}, [{ numero: 1, cAtivSN: '07', cClassTrib: '000001', baseCalculo: '1000.00', valorImpostoSeletivo: '0.00' }]));
post('na-atividade-crt', 'ativ-01-vis', 'vIS na família CRT entra no totalItem', N, ni({}, [{ numero: 1, cAtivSN: '01', cClassTrib: '000001', baseCalculo: '950.00', valorImpostoSeletivo: '50.00' }]));
post('na-atividade-crt', 'vis-ausente', 'vIS ausente na família CRT: VSN-003', N, ni({}, [{ numero: 1, cAtivSN: '01', cClassTrib: '000001', baseCalculo: '950.00' }]));
for (const t of [0, 1, 2, 3, 4, 9]) for (const [rs, ro] of REG)
  post('na-tprbsn', `tprbsn-${t}-${rs}`, `tpRBSN ${t} no nao-assistido (${rs})`, N, ni(ro, [{ numero: 1, cAtivSN: '01', cClassTrib: CT[t], baseCalculo: '1000.00', valorImpostoSeletivo: '0.00', ...(t === 4 ? { ncm: NCM } : {}) }]));
for (const e of ['1', '2', '3', '4', '9', ''])
  post('na-compragov', `ente-${e || 'vazio'}`, 'compra governamental no nao-assistido', N, ni({ tpEnteGov: e, data: '2029-06-01' }));
for (const d of ['2028-12-31', '2030-01-01', '2033-01-01'])
  post('na-compragov', `ente2-${d}`, 'fator por ano no nao-assistido', N, ni({ tpEnteGov: '2', data: d }));

// ---- NFS-e: regimes
for (const o of ['3', '4']) for (const r1 of ['1', '2', '3']) for (const r2 of ['1', '2', '3'])
  post('na-nfse-regime', `op${o}-ibs${r1}-trib${r2}`, 'enquadramento NFS-e: (opSimpNac, regApIBSCBSSN) e regApTribSN → regime / ISS fora do Simples', N, nfse({ opSimpNac: o, regApIBSCBSSN: r1, regApTribSN: r2 }), { rep: o === '3' && r1 === '2' && r2 === '1' });
for (const [s, o] of [['op1', { opSimpNac: '1', regApIBSCBSSN: undefined, regApTribSN: undefined }], ['op2-mei', { opSimpNac: '2', regApIBSCBSSN: undefined, regApTribSN: undefined }], ['op1-com-regap', { opSimpNac: '1' }], ['op2-com-regap', { opSimpNac: '2' }],
  ['op0', { opSimpNac: '0' }], ['op5', { opSimpNac: '5' }], ['op-abc', { opSimpNac: 'abc' }], ['op-vazio', { opSimpNac: '' }], ['op-ausente', { opSimpNac: undefined }], ['op3-sem-regap', { regApIBSCBSSN: undefined, regApTribSN: undefined }], ['op3-sem-ibs', { regApIBSCBSSN: undefined }], ['op3-sem-trib', { regApTribSN: undefined }],
  ['op3-ibs0', { regApIBSCBSSN: '0' }], ['op3-ibs4', { regApIBSCBSSN: '4' }], ['op3-trib0', { regApTribSN: '0' }], ['op3-trib4', { regApTribSN: '4' }], ['op3-ibs-abc', { regApIBSCBSSN: 'x' }], ['op3-trib-abc', { regApTribSN: 'x' }], ['op4-sem-regap', { opSimpNac: '4', regApIBSCBSSN: undefined, regApTribSN: undefined }],
  ['op-numero-json', { opSimpNac: 3 }], ['op-espacos', { opSimpNac: ' 3 ' }]])
  post('na-nfse-regime', s, 'opSimpNac/regApIBSCBSSN/regApTribSN: VSN-019/030/031/032', N, nfse(o));
post('na-nfse-regime', 'sem-itens-vazios', 'NFS-e sem itens', N, nfse({ itens: [] }));
post('na-nfse-regime', 'dois-itens', 'NFS-e com 2 itens: VSN-034', N, nfse({ itens: [nit(), nit({ numero: 2 })] }));
post('na-nfse-regime', 'tres-itens', 'NFS-e com 3 itens: VSN-034', N, nfse({ itens: [nit(), nit({ numero: 2 }), nit({ numero: 3 })] }));
post('na-nfse-regime', 'item-nulo', 'NFS-e com item null (itemSeguro)', N, nfse({ itens: [null] }));
post('na-nfse-regime', 'item-vazio', 'NFS-e com item {}', N, nfse({ itens: [{}] }));
post('na-nfse-regime', 'item-nulo-dois', 'itens [null,null]: 2 itens', N, nfse({ itens: [null, null] }));
post('na-nfse-regime', 'nfse-2026', 'NFS-e antes de 2027', N, nfse({ data: '2026-12-31' }));
post('na-nfse-regime', 'nfse-impedimento', 'impedimentoSublimite=true com SN_PLENO: aviso "diverge"', N, nfse({}, {}, linha({ impedimentoSublimite: true })));
post('na-nfse-regime', 'nfse-regap2-trib1', 'regApIBSCBSSN=2 com regApTribSN=1: aviso incoerente', N, nfse({ regApIBSCBSSN: '2', regApTribSN: '1' }));
post('na-nfse-regime', 'nfse-sublimite-impedimento-false', 'SN_SUBLIMITE sem impedimento: aviso diverge', N, nfse({ regApIBSCBSSN: '2', regApTribSN: '2' }, {}, linha({ impedimentoSublimite: false })));
post('na-nfse-regime', 'nfse-sublimite-impedimento-true', 'SN_SUBLIMITE com impedimento: coerente', N, nfse({ regApIBSCBSSN: '2', regApTribSN: '2' }, {}, linha({ impedimentoSublimite: true })));

// ---- EscolhaParAliquotasService: ramos
const nitm = (a, o = {}) => nit({ cAtivSN: a, ...o });
for (const a of ['07', '08', '09', '10', '11', '12', '13', '14', '90'])
  post('na-escolha-par', `padrao-ativ-${a}`, `PADRAO / ramo base da atividade ${a} (anexo ${['09'].includes(a) ? 'III|V' : 'III/IV'})`, N, nfse({}, nitm(a, a === '90' ? { cClassTrib: '410001' } : {})), { rep: a === '07' });
for (const f of [true, false, null])
  post('na-escolha-par', `fatorr-${f}-ativ-09`, 'fator R decide III x V na atividade 09 (VSN-040 se ausente)', N, nfse({}, nitm('09'), f === null ? del(linha(), 'fatorR') : linha({ fatorR: f })));
post('na-escolha-par', 'fatorr-ausente-ativ-07', 'fatorR irrelevante fora da 09', N, nfse({}, nitm('07'), del(linha(), 'fatorR')));
post('na-escolha-par', 'fatorr-ausente-tprbsn0', 'FATOR_R_AUSENTE mesmo com tpRBSN sem alíquota', N, nfse({}, nitm('09', { cClassTrib: '410001' }), del(linha(), 'fatorR')));
post('na-escolha-par', 'ativ-9-sem-zero', 'cAtivSN "9" normalizado para 09', N, nfse({}, nitm('9')));
for (const t of ['1', '2', '3', '4', '0', '5', 'x', '', ' 2 ']) post('na-escolha-par', `tribissqn-${t.trim() || 'vazio'}`, 'tribISSQN: 1=padrão, 2..4=ISS_NAO_INCIDE, fora do domínio VSN-036', N, nfse({}, nitm('07', { tribISSQN: t, tpRetISSQN: t === '1' ? '1' : undefined })));
post('na-escolha-par', 'tribissqn-ausente-07', 'tribISSQN ausente com issNoSimples: VSN-036', N, nfse({}, nitm('07', { tribISSQN: undefined, tpRetISSQN: undefined })));
post('na-escolha-par', 'tribissqn-ausente-08', 'tribISSQN ausente sem issNoSimples (atividade 08)', N, nfse({}, nitm('08', { tribISSQN: undefined, tpRetISSQN: undefined })));
for (const t of ['1', '2', '3', '0', '4', 'x']) post('na-escolha-par', `tpret-${t}`, 'tpRetISSQN: 2/3=ISS_RETIDO, fora de 1..3 VSN-037', N, nfse({}, nitm('07', { tpRetISSQN: t })));
post('na-escolha-par', 'tpret-ausente-trib1', 'tpRetISSQN ausente com tribISSQN=1: VSN-037', N, nfse({}, nitm('07', { tpRetISSQN: undefined })));
post('na-escolha-par', 'tpret-com-trib2', 'tpRetISSQN com tribISSQN 2: desconsiderado (E0580)', N, nfse({}, nitm('07', { tribISSQN: '2', tpRetISSQN: '2' })));
post('na-escolha-par', 'tpret-com-trib4', 'tpRetISSQN com tribISSQN 4: desconsiderado (E0580)', N, nfse({}, nitm('07', { tribISSQN: '4', tpRetISSQN: '3' })));
for (const a of ['12', '13', '07', '08']) for (const b of ['1', '2', '3', '4', '9'])
  post('na-escolha-par', `tpbm-${b}-ativ-${a}`, 'tpBM: 1=ISENCAO_MUNICIPAL, desconsiderado sem admiteBeneficioMunicipal (E0536), fora de 1..4 VSN-038', N, nfse({}, nitm(a, { tpBM: b })));
post('na-escolha-par', 'tpbm-1-tpret-2-ativ-12', 'tpBM 1 com tpRetISSQN 2: aviso E0594, vale isenção', N, nfse({}, nitm('12', { tpBM: '1', tpRetISSQN: '2' })));
post('na-escolha-par', 'tpbm-1-tpret-3-ativ-13', 'tpBM 1 com tpRetISSQN 3: aviso E0594', N, nfse({}, nitm('13', { tpBM: '1', tpRetISSQN: '3' })));
post('na-escolha-par', 'tpbm-1-tpret-1-ativ-12', 'tpBM 1 com tpRetISSQN 1: sem aviso', N, nfse({}, nitm('12', { tpBM: '1', tpRetISSQN: '1' })));
post('na-escolha-par', 'tpbm-abc', 'tpBM não numérico: VSN-038', N, nfse({}, nitm('12', { tpBM: 'abc' })));
post('na-escolha-par', 'tpbm-vazio', 'tpBM vazio: ausente', N, nfse({}, nitm('12', { tpBM: '' })));
post('na-escolha-par', 'tpbm-1-tribissqn-2', 'tpBM 1 com tribISSQN 2 na atividade 12: ordem NAO_INCIDE antes de ISENCAO', N, nfse({}, nitm('12', { tpBM: '1', tribISSQN: '2', tpRetISSQN: undefined })));
post('na-escolha-par', 'tpret-2-tribissqn-2', 'tribISSQN 2 vence tpRetISSQN', N, nfse({}, nitm('07', { tribISSQN: '2', tpRetISSQN: '2' })));
// par sem redistribuição
for (const [s, l] of [
  ['par-sem-so-cbs', linha({ anexoIII: { ...par('2.2154', '0.0257'), semRedistribuicaoISS: { pCBSSN: '1.99' } } })],
  ['par-sem-so-ibs', linha({ anexoIII: { ...par('2.2154', '0.0257'), semRedistribuicaoISS: { pIBSSN: '0.0231' } } })],
  ['par-sem-vazio', linha({ anexoIII: { ...par('2.2154', '0.0257'), semRedistribuicaoISS: {} } })],
  ['par-sem-ausente', linha({ anexoIII: par('2.2154', '0.0257') })],
  ['par-com-sem-cbs', linha({ anexoIII: { pIBSSN: '0.0257', semRedistribuicaoISS: par('1.99', '0.0231') } })],
  ['par-com-sem-ibs', linha({ anexoIII: { pCBSSN: '2.2154', semRedistribuicaoISS: par('1.99', '0.0231') } })],
  ['anexoIII-ausente', del(linha(), 'anexoIII')], ['anexoIII-nulo', linha({ anexoIII: null })],
]) { post('na-escolha-par', `${s}-padrao`, 'par com/sem redistribuição e alíquotas ausentes (VSN-004/006 com caminho)', N, nfse({}, nitm('07'), l)); post('na-escolha-par', `${s}-nao-incide`, 'idem, regra ISS_NAO_INCIDE (sem redistribuição)', N, nfse({}, nitm('07', { tribISSQN: '2', tpRetISSQN: undefined }), l)); }
post('na-escolha-par', 'anexoV-nao-incide-sem-par-sem', 'anexo V sem par "sem": aviso e par com', N, nfse({}, nitm('09', { tribISSQN: '2', tpRetISSQN: undefined }), linha({ fatorR: false })));
post('na-escolha-par', 'anexoV-fora-simples', 'anexo V com ISS fora do Simples sem par sem', N, nfse({ regApTribSN: '2' }, nitm('09'), linha({ fatorR: false })));
post('na-escolha-par', 'anexoIV-fora-simples', 'anexo IV com ISS fora do Simples (par sem)', N, nfse({ regApTribSN: '3' }, nitm('13')));
post('na-escolha-par', 'anexoIV-isencao', 'anexo IV com isenção (tpBM 1 na 13)', N, nfse({}, nitm('13', { tpBM: '1' })));
post('na-escolha-par', 'anexoIV-retido', 'anexo IV retido', N, nfse({}, nitm('14', { tpRetISSQN: '2' })));
post('na-escolha-par', 'ativ-08-nao-incide', 'ATIVIDADE_SEM_ISS vs tribISSQN 2: fora-do-simples primeiro, depois sem ISS', N, nfse({}, nitm('08', { tribISSQN: '2', tpRetISSQN: undefined })));
post('na-escolha-par', 'ativ-11-retido', 'atividade 11 (sem ISS) com retenção', N, nfse({}, nitm('11', { tpRetISSQN: '2' })));
post('na-escolha-par', 'fora-simples-e-retido', 'ISS_FORA_DO_SIMPLES vence retido', N, nfse({ regApTribSN: '2' }, nitm('07', { tpRetISSQN: '2' })));
post('na-escolha-par', 'crt2-iss-fora', 'família CRT 2: ISS_FORA_DO_SIMPLES por CRT=2 (anexos I a II sem ISS)', N, ni({ CRT: '2' }));
// ISS na família CRT (desconsiderados)
for (const [s, o] of [['tribissqn', { tribISSQN: '2' }], ['tpret', { tpRetISSQN: '2' }], ['tpbm', { tpBM: '1' }], ['os-tres', { tribISSQN: '1', tpRetISSQN: '2', tpBM: '1' }], ['invalidos', { tribISSQN: 'x', tpRetISSQN: 'y', tpBM: 'z' }]])
  post('na-iss-crt', `crt-iss-${s}`, 'campos de ISS na família CRT: desconsiderados com aviso', N, ni({}, [{ numero: 1, cAtivSN: '01', cClassTrib: '000001', baseCalculo: '1000.00', valorImpostoSeletivo: '0.00', ...o }]));
// NFS-e: vIS, base, tpRBSN, alíquotas 2 casas, ente
for (const v of ['0', '0.00', '10.00', '-1', 'abc', '', '1.234']) post('na-nfse-item', `vis-${v.replace(/\W/g, '_') || 'vazio'}`, 'IS não admitido na NFS-e: zero ou ausente; VSN-035/003', N, nfse({}, nitm('07', { valorImpostoSeletivo: v })));
for (const [s, b] of [['0', '0'], ['centavo', '0.01'], ['333-33', '333.33'], ['10000', '10000.00'], ['max', '9999999999999.99'], ['14-int', '99999999999999.99'], ['negativo', '-1'], ['letras', 'x'], ['vazio', ''], ['3-casas', '1.005'], ['sublimite', '4800000.01'], ['nulo', null]])
  post('na-nfse-item', `base-${s}`, 'baseCalculo na NFS-e (alíquota arredondada a 2 casas)', N, nfse({}, nitm('07', { baseCalculo: b })), { rep: s === '333-33' });
post('na-nfse-item', 'base-ausente', 'baseCalculo ausente na NFS-e', N, nfse({}, nitm('07', { baseCalculo: undefined })));
for (const t of [0, 1, 2, 3, 9]) post('na-nfse-item', `tprbsn-${t}`, `tpRBSN ${t} no vocabulário NFSE (só 1 exige alíquota)`, N, nfse({}, nitm('07', { cClassTrib: CT[t] })));
for (const [s, c] of [['410010-tprbsn2', '410010'], ['820001-tprbsn9', '820001'], ['010001-tprbsn9', '010001'], ['200021-nbs', '200021'], ['000006', '000006'], ['010002-nbs', '010002'], ['200019-tprbsn0', '200019'], ['999999', '999999'], ['820006-tprbsn0', '820006'], ['811002', '811002'], ['620001-nao-impl', '620001'], ['800001-nao-impl', '800001'], ['200004-ncm', '200004']])
  post('na-nfse-item', `cclass-${s}`, 'cClassTrib na NFS-e: tpRBSN, nomenclatura e não implementado', N, nfse({}, nitm('07', { cClassTrib: c })));
for (const [s, o] of [['nbs-valido', { nbs: NBS }], ['ncm-valido', { ncm: NCM }], ['ambos', { ncm: NCM, nbs: NBS }], ['nbs-curto', { nbs: '1010' }], ['nbs-inexistente', { nbs: '999999999' }], ['ncm-zero', { ncm: '00000000' }], ['nbs-alias', { NBS: NBS }]])
  post('na-nfse-item', `nomenclatura-${s}`, 'NCM/NBS na NFS-e', N, nfse({}, nitm('07', o)));
for (const e of ['1', '2', '3', '4', '7', '']) post('na-nfse-item', `ente-${e || 'vazio'}`, 'compra governamental na NFS-e (alíquotas 2 casas após transformação)', N, nfse({ tpEnteGov: e, data: '2029-06-01' }));
for (const d of ['2027-03-15', '2028-12-31', '2030-01-01', '2033-03-03']) post('na-nfse-item', `ente2-${d}`, 'fator de transição por ano na NFS-e', N, nfse({ tpEnteGov: '2', data: d }));
post('na-nfse-item', 'ente1-2029', 'União na NFS-e: soma 2.2154+0.0257 arredondada a 2 casas', N, nfse({ tpEnteGov: '1', data: '2029-06-01' }));
post('na-nfse-item', 'arredonda-2-casas', 'arredondamento 2 casas HALF_EVEN da alíquota (2.2154→2.22; 0.0257→0.03)', N, nfse({}, nitm('07')));
post('na-nfse-item', 'arredonda-meio', 'alíquota x.xx5 HALF_EVEN', N, nfse({}, nitm('07'), linha({ anexoIII: { ...par('2.225', '0.035'), semRedistribuicaoISS: par('1.985', '0.025') } })));
post('na-nfse-item', 'arredonda-meio-2', 'alíquota x.xx5 com 34 casas', N, nfse({}, nitm('07'), linha({ anexoIII: { ...par('2.2250000000000000000000000000000001', '0.0350000000000000000000000000000000'), semRedistribuicaoISS: par('1.99', '0.0231') } })));
post('na-nfse-item', 'numero-nulo', 'NFS-e item sem numero: VSN-010', N, nfse({}, nitm('07', { numero: undefined })));
post('na-nfse-item', 'numero-2', 'NFS-e item numero 2: nObj', N, nfse({}, nitm('07', { numero: 2 })));
post('na-nfse-item', 'item-campos-extra', 'item com cbs/ibs ignorados (pCBSSN no item)', N, nfse({}, nitm('07', { pCBSSN: '9', pIBSSN: '9' })));
post('na-nfse-item', 'valores-grandes-aliq-altas', 'base e alíquotas máximas: memoriaCalculo com milhar', N, nfse({}, nitm('07', { baseCalculo: '9999999999999.99' }), linha({ anexoIII: { ...par('999.9999999999999999999999999999999999', '999.9999999999999999999999999999999999'), semRedistribuicaoISS: par('1', '1') } })));
// itens múltiplos CRT no nao-assistido
post('na-itens-crt', 'tres-itens-atividades', 'itens múltiplos CRT com atividades 01..04 e totais', N, ni({}, [1, 2, 3, 4].map((n) => ({ numero: n, cAtivSN: '0' + n, cClassTrib: '000001', baseCalculo: `${n}00.10`, valorImpostoSeletivo: '0.00' }))));
post('na-itens-crt', 'itens-ordem-invertida', 'reordenação por nObj; resolução na ordem de entrada', N, ni({}, [{ numero: 3, cAtivSN: '03', cClassTrib: '000001', baseCalculo: '30.00', valorImpostoSeletivo: '0.00' }, { numero: 1, cAtivSN: '01', cClassTrib: '000001', baseCalculo: '10.00', valorImpostoSeletivo: '0.00' }]));
post('na-itens-crt', 'item-nulo', 'item null no nao-assistido (itemSeguro)', N, ni({}, [null, { numero: 2, cAtivSN: '01', cClassTrib: '000001', baseCalculo: '10.00', valorImpostoSeletivo: '0.00' }]));
post('na-itens-crt', 'itens-60', '60 itens no nao-assistido', N, ni({}, Array.from({ length: 60 }, (_, i) => ({ numero: 60 - i, cAtivSN: '0' + ((i % 4) + 1), cClassTrib: '000001', baseCalculo: `${i + 1}.35`, valorImpostoSeletivo: '0.00' }))));
post('na-itens-crt', 'misto-erro-ok', 'item com erro e item ok', N, ni({}, [{ numero: 1, cAtivSN: '01', cClassTrib: '000001', baseCalculo: 'abc', valorImpostoSeletivo: '0.00' }, { numero: 2, cAtivSN: '01', cClassTrib: '000001', baseCalculo: '10.00', valorImpostoSeletivo: '0.00' }]));
post('na-itens-crt', 'misto-nao-impl', 'item NAO_IMPLEMENTADO no nao-assistido: resolução ITEM_NAO_IMPLEMENTADO', N, ni({}, [{ numero: 1, cAtivSN: '01', cClassTrib: '620001', baseCalculo: '10.00', valorImpostoSeletivo: '0.00' }, { numero: 2, cAtivSN: '01', cClassTrib: '000001', baseCalculo: '10.00', valorImpostoSeletivo: '0.00' }]));
post('na-itens-crt', 'nomenclatura-ncm', 'NCM no nao-assistido (CRT)', N, ni({}, [{ numero: 1, cAtivSN: '01', cClassTrib: '200002', baseCalculo: '10.00', valorImpostoSeletivo: '0.00', ncm: NCM }]));
post('na-itens-crt', 'nomenclatura-ambos', 'NCM e NBS juntos: VSN-041', N, ni({}, [{ numero: 1, cAtivSN: '01', cClassTrib: '000001', baseCalculo: '10.00', valorImpostoSeletivo: '0.00', ncm: NCM, nbs: NBS }]));
post('na-itens-crt', 'cclass-ausente', 'cClassTrib ausente', N, ni({}, [{ numero: 1, cAtivSN: '01', baseCalculo: '10.00', valorImpostoSeletivo: '0.00' }]));
post('na-itens-crt', 'cclass-desconhecido', 'cClassTrib desconhecido', N, ni({}, [{ numero: 1, cAtivSN: '01', cClassTrib: '999999', baseCalculo: '10.00', valorImpostoSeletivo: '0.00' }]));
post('na-itens-crt', 'erro-global-e-aliquota-invalida', 'erro global VSN-012 e alíquota inválida: só o global', N, ni({ data: 'x', aliquotasEfetivas: linha({ anexoI: par('x', 'y') }) }));
post('na-itens-crt', 'aliquota-invalida-e-regime-erro', 'alíquota inválida com regime inválido (CRT 5)', N, ni({ CRT: '5', aliquotasEfetivas: linha({ anexoI: par('x', 'y') }) }));

// ===================================================================== GET
// erros
for (let i = 0; i <= 52; i++) get('get-erros', `vsn-${String(i).padStart(3, '0')}`, i === 0 || (i >= 1 && i <= 7) || (i >= 10 && i <= 51) ? 'catálogo VSN: código existente' : 'catálogo VSN: código aposentado/inexistente (404 sem corpo)', ER, `codigo=VSN-${String(i).padStart(3, '0')}`, { rep: [1, 27, 40].includes(i) });
for (const c of ['VSN-999', 'VSN-998', 'VSN-1000', 'vsn-001', 'Vsn-001', ' VSN-001', 'VSN-001 ', 'VSN-1', 'VSN-0001', 'REG-001', 'CAL-001', 'VAL-001', 'x', '', 'VSN-001%0A', 'VSN-001;', "VSN-001'", 'VSN%2D001', 'VSN-%30%30%31', 'VSN-001&codigo=VSN-002', 'VSN-0١١'])
  get('get-erros', `codigo-${c.replace(/\W/g, '_') || 'vazio'}`, 'codigo: formato, caixa, espaços, outros prefixos e codificação', ER, `codigo=${c}`);
get('get-erros', 'sem-parametro', 'codigo ausente: 400 parâmetro obrigatório', ER, '');
get('get-erros', 'param-outro-nome', 'parâmetro com outro nome: 400', ER, 'code=VSN-001');
get('get-erros', 'codigo-repetido', 'codigo repetido: primeiro valor?', ER, 'codigo=VSN-001&codigo=VSN-002');
get('get-erros', 'codigo-so-chave', 'codigo sem valor', ER, 'codigo');
get('get-erros', 'barra-final', 'barra final em /erros', ER + '/', 'codigo=VSN-001', {});
// atividades (lista)
const A = AT;
for (const d of ['2027-03-15', '2027-01-01', '2026-12-31', '2099-12-31', '9999-12-31', '2027-02-29', '2027-02-30', '15/03/2027', '2027-3-5', '', 'abc', '2027-03-15T10:00:00', '20270315'])
  get('get-atividades', `data-${d.replace(/\W/g, '_') || 'vazia'}`, 'data: obrigatória, formato e vigência (vazia antes de 2027-01-01)', A, `data=${d}`, { rep: d === '2027-03-15' });
get('get-atividades', 'sem-data', 'data ausente: 400', A, '');
get('get-atividades', 'data-repetida', 'data repetida', A, 'data=2027-03-15&data=2028-01-01');
for (const a of ['I', 'II', 'III', 'IV', 'V', 'I,II', 'III,V', 'I,II,III,IV,V', 'III&anexos=V', 'I,,III', '', 'VI', 'i', 'iii', 'III,v', ' III', 'III ', '1', 'I;II', 'IV,IV', 'V,III'])
  get('get-atividades', `anexos-${a.replace(/\W/g, '_') || 'vazio'}`, 'anexos: filtro, derivação de disponível/anexosFaltantes/modoFatorR, 400 fora do domínio', A, `data=2027-03-15&anexos=${a}`);
for (const t of ['55', '65', '57', '67', '63', '93', '62', '91', '77', '999', 'abc', '', '055', ' 55', '-1', '1.5', '2147483648'])
  get('get-atividades', `tpdoc-${t.replace(/\W/g, '_') || 'vazio'}`, 'tpDoc: admissivelNoDocumento, 400 não numérico/desconhecido', A, `data=2027-03-15&tpDoc=${t}`);
for (const c of ['000001', '410001', '410005', '550001', '410008', '410004', '999999', 'abc', '', ' 000001', '620001', '200019', '820001', '1'])
  get('get-atividades', `cclasstrib-${c.replace(/\W/g, '_') || 'vazio'}`, 'cClassTrib: compativelComClassTrib (vedado em não tributável), 400 desconhecido', A, `data=2027-03-15&cClassTrib=${c}`);
for (const [s, q] of [['tpdoc-55-cclass-000001', 'tpDoc=55&cClassTrib=000001'], ['tpdoc-91-cclass-410001-anexos-III', 'tpDoc=91&cClassTrib=410001&anexos=III'], ['tpdoc-65-anexos-vazio', 'tpDoc=65&anexos='], ['tpdoc-91-anexos-V', 'tpDoc=91&anexos=V'], ['tpdoc-abc-anexos-vi', 'tpDoc=abc&anexos=VI'], ['cclass-999999-tpdoc-999', 'cClassTrib=999999&tpDoc=999'], ['tpdoc-57-anexos-I-II', 'tpDoc=57&anexos=I,II']])
  get('get-atividades', `combo-${s}`, 'combinação de filtros e ordem de validação (anexos, tpDoc, cClassTrib)', A, `data=2027-03-15&${q}`);
get('get-atividades', 'data-2026-com-filtros', 'data pré-vigência com filtros: lista vazia', A, 'data=2026-12-31&tpDoc=55&anexos=III');
get('get-atividades', 'data-2026-tpdoc-abc', 'data pré-vigência com tpDoc inválido', A, 'data=2026-12-31&tpDoc=abc');
get('get-atividades', 'data-2030-completa', 'lista em 2030', A, 'data=2030-01-01');
get('get-atividades', 'barra-final', 'barra final em /atividades', A + '/', 'data=2027-03-15');
get('get-atividades', 'param-desconhecido', 'parâmetro desconhecido ignorado', A, 'data=2027-03-15&foo=bar');
// atividade por código
for (const a of ['01', '02', '03', '04', '05', '06', '07', '08', '09', '10', '11', '12', '13', '14', '90'])
  get('get-atividade-codigo', `codigo-${a}`, 'atividade por código (15 linhas do catálogo)', `${A}/${a}`, 'data=2027-03-15', { rep: a === '09' });
for (const c of ['77', '1', '9', '00', '15', '91', 'abc', '%20', '01%20', '009', '١', 'ab%2Fcd', '0', '99'])
  get('get-atividade-codigo', `inexistente-${c.replace(/\W/g, '_')}`, 'código inexistente/inválido: 404 de corpo vazio', `${A}/${c}`, 'data=2027-03-15');
get('get-atividade-codigo', '09-sem-data', 'sem data: 400', `${A}/09`, '');
get('get-atividade-codigo', '09-data-invalida', 'data inválida: 400', `${A}/09`, 'data=15/03/2027');
get('get-atividade-codigo', '09-2026', 'data anterior à vigência: 404', `${A}/09`, 'data=2026-12-31');
get('get-atividade-codigo', '09-anexos-III', 'anexos ignorado em /{codigo}: OPCIONAL', `${A}/09`, 'data=2027-03-15&anexos=III');
get('get-atividade-codigo', '09-anexos-vi', 'anexos inválido em /{codigo}', `${A}/09`, 'data=2027-03-15&anexos=VI');
get('get-atividade-codigo', '90-cclass-000001', 'atividade 90 com cClassTrib tpRBSN 1: incompatível', `${A}/90`, 'data=2027-03-15&cClassTrib=000001');
get('get-atividade-codigo', '90-cclass-410001', 'atividade 90 com tpRBSN 0: compatível', `${A}/90`, 'data=2027-03-15&cClassTrib=410001');
get('get-atividade-codigo', '90-cclass-410005', 'atividade 90 com tpRBSN 9: compatível', `${A}/90`, 'data=2027-03-15&cClassTrib=410005');
get('get-atividade-codigo', '90-cclass-410008', 'atividade 90 com tpRBSN 2: incompatível', `${A}/90`, 'data=2027-03-15&cClassTrib=410008');
get('get-atividade-codigo', '90-cclass-999999', 'cClassTrib desconhecido: 400', `${A}/90`, 'data=2027-03-15&cClassTrib=999999');
get('get-atividade-codigo', '05-tpdoc-55', 'atividade 05 em tpDoc 55: admissivelNoDocumento false', `${A}/05`, 'data=2027-03-15&tpDoc=55');
get('get-atividade-codigo', '05-tpdoc-57', 'atividade 05 em tpDoc 57: true', `${A}/05`, 'data=2027-03-15&tpDoc=57');
get('get-atividade-codigo', '01-tpdoc-abc', 'tpDoc inválido: 400', `${A}/01`, 'data=2027-03-15&tpDoc=abc');
get('get-atividade-codigo', '01-tpdoc-999', 'tpDoc desconhecido: 400', `${A}/01`, 'data=2027-03-15&tpDoc=999');
get('get-atividade-codigo', '07-tpdoc-91-cclass-000001', 'tpDoc e cClassTrib', `${A}/07`, 'data=2027-03-15&tpDoc=91&cClassTrib=000001');
for (const d of ['2027-01-01', '2033-03-03', '2099-12-31']) get('get-atividade-codigo', `09-${d}`, 'atividade em várias datas', `${A}/09`, `data=${d}`);
// versão, probes e métodos
get('get-versao', 'versao', 'versão do app e da base (GET /api/versao)', '/api/versao', '', { rep: true });
get('get-versao', 'versao-status', 'versão/status do perfil offline', '/api/versao/status', '', { rep: true });
get('get-versao', 'versao-sem-api', 'sem /api: 404', '/versao', '');
get('get-versao', 'versao-barra-final', 'barra final', '/api/versao/', '');
get('get-versao', 'versao-query', 'query ignorada', '/api/versao', 'x=1');
add('get-versao', 'versao-post', 'POST em /versao: 405', { rota: '/api/versao', metodo: 'POST', obj: {} });
add('get-versao', 'versao-put', 'PUT em /versao: 405', { rota: '/api/versao', metodo: 'PUT', obj: {} });
add('get-versao', 'versao-delete', 'DELETE em /versao: 405', { rota: '/api/versao', metodo: 'DELETE' });
add('get-versao', 'versao-options', 'OPTIONS em /versao', { rota: '/api/versao', metodo: 'OPTIONS' });
add('get-versao', 'versao-head', 'HEAD em /versao', { rota: '/api/versao', metodo: 'HEAD' });
add('get-versao', 'erros-post', 'POST em /erros: 405', { rota: ER, metodo: 'POST', obj: {}, query: 'codigo=VSN-001' });
add('get-versao', 'atividades-post', 'POST em /atividades: 405', { rota: AT, metodo: 'POST', obj: {}, query: 'data=2027-03-15' });
add('get-versao', 'atividade-codigo-post', 'POST em /atividades/09: 405', { rota: AT + '/09', metodo: 'POST', obj: {}, query: 'data=2027-03-15' });
add('get-versao', 'atividades-delete', 'DELETE em /atividades: 405', { rota: AT, metodo: 'DELETE', query: 'data=2027-03-15' });
add('get-versao', 'atividades-options', 'OPTIONS em /atividades', { rota: AT, metodo: 'OPTIONS', query: 'data=2027-03-15' });
add('get-versao', 'atividades-head', 'HEAD em /atividades', { rota: AT, metodo: 'HEAD', query: 'data=2027-03-15' });
for (const [s, r] of [['raiz', '/'], ['api-raiz', '/api'], ['api-barra', '/api/'], ['api-docs', '/api/api-docs'], ['swagger', '/api/swagger-ui/index.html'], ['actuator-health', '/api/actuator/health'], ['calculadora-raiz', '/api/calculadora'], ['simples-nacional-raiz', '/api/calculadora/simples-nacional'], ['observabilidade-raiz', '/api/calculadora/observabilidade'],
  ['dados-abertos-ufs', '/api/calculadora/dados-abertos/ufs'], ['dados-abertos-ncm', '/api/calculadora/dados-abertos/ncm/vigentes'], ['dados-abertos-grupos', '/api/calculadora/dados-abertos/dfe/grupos'], ['observabilidade-erros-regular', '/api/calculadora/observabilidade/erros'], ['observabilidade-simples-raiz', '/api/calculadora/observabilidade/simples-nacional/nao-assistido/x'],
  ['aliquotas-simples', '/api/calculadora/simples-nacional/aliquotas'], ['xyz', '/api/calculadora/xyz'], ['traversal', '/api/calculadora/../versao'], ['percent-encoded-barra', '/api/calculadora/simples-nacional/atividades%2F09'], ['ponto-e-virgula', '/api/versao;jsessionid=1']])
  get('get-sondagem', s, 'rota inexistente ou fora do escopo do Simples (dados abertos não existem neste serviço)', r, r.includes('atividades') ? 'data=2027-03-15' : '');

// ---- poda determinística por grupo (alvo: ~480 casos-base + repetições <= 500)
const CAP = { 'classico-base': 15, 'classico-arredondamento': 10, 'classico-aliquota': 14, 'classico-tprbsn': 18, 'classico-cclasstrib': 14, 'classico-escopo': 14, 'classico-tpdoc': 18, 'classico-data': 10, 'classico-atividade': 16, 'classico-compragov': 17, 'classico-nomenclatura': 18, 'classico-itens': 14, 'http-estrutura': 26,
  'na-crt': 12, 'na-tpdoc': 8, 'na-vocabulario': 5, 'na-aliquotas': 18, 'na-atividade-crt': 8, 'na-tprbsn': 12, 'na-compragov': 6, 'na-nfse-regime': 24, 'na-escolha-par': 38, 'na-iss-crt': 4, 'na-nfse-item': 28, 'na-itens-crt': 8,
  'get-erros': 32, 'get-atividades': 30, 'get-atividade-codigo': 22, 'get-versao': 12, 'get-sondagem': 8 };
const MUST = /vetor|todos-erros|item-null|nao-implementado-62|nao-implementado-e-valido|sem-aliquotas-efetivas|erros-globais-todos|corpo-vazio-objeto|ente2-crt2-2033|tprbsn-1-atividade-90|vsn-001$|vsn-027|vsn-999|vsn-008|vsn-009|ativ-09|fatorr-|tpbm-1-tpret-2|crt-1-reg-1|crt-4-reg-2|data-2026|metodo-get--classico|ct-text-plain--classico|json-objeto-vazio|versao$|versao-status|codigo-77|09-anexos-III|90-cclass-000001/;
const porGrupo = {};
for (const c of casos) (porGrupo[c.grupo] = porGrupo[c.grupo] || []).push(c);
const mantidos = [];
for (const [g, lista] of Object.entries(porGrupo)) {
  const cap = CAP[g];
  if (cap === undefined) throw new Error('grupo sem cap ' + g);
  const fixos = lista.filter((c) => c.rep || MUST.test(c.nome));
  const resto = lista.filter((c) => !fixos.includes(c));
  const livres = Math.max(0, cap - fixos.length);
  const esc = new Set();
  if (livres > 0 && resto.length) for (let k = 0; k < Math.min(livres, resto.length); k++) esc.add(Math.floor((k * resto.length) / Math.min(livres, resto.length)));
  const sel = new Set([...fixos, ...resto.filter((_, i) => esc.has(i))]);
  for (const c of lista) if (sel.has(c)) mantidos.push(c);
}
const base = mantidos;
const todos = base.map((c) => ({ ...c }));
let rep = 0;
for (const c of base) if (c.rep) { rep++; todos.push({ ...c, nome: c.nome + '__rep2', repeteDe: c.nome }); }
const originais = todos.filter((c) => !c.repeteDe);
originais.forEach((c, i) => { c.lote = Math.floor(i / 60) + 1; });
const ult = Math.max(...originais.map((c) => c.lote));
todos.filter((c) => c.repeteDe).forEach((c) => { c.lote = ult + 1; });
fs.writeFileSync(out, JSON.stringify(todos));
console.log('casos-base', base.length, 'repetições', rep, 'total', todos.length, 'lotes', ult + 1);
