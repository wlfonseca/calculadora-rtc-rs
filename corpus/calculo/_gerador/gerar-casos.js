#!/usr/bin/env node
// Gera a lista de casos de corpus/calculo (entradas apenas). Uso: node gerar-casos.js <cls.json> <saida casos.json>
// cls.json vem do banco de referência V0059 (classificações com NCM/NBS concretos). Não escreve nada em corpus/.
const fs = require('fs');
const cls = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
const out = process.argv[3];

const R = (s) => `__RAW:${s}__`; // número cru no JSON (precisão, notação científica)
const ser = (o) => JSON.stringify(o, null, 2).replace(/"__RAW:(.*?)__"/g, '$1');

const RG = '/api/calculadora/regime-geral';
const OB = '/api/calculadora/observabilidade/regime-geral';
const NF = '/api/calculadora/nfse/base-calculo';
const ROTA_SLUG = { [RG]: 'regime-geral', [OB]: 'observabilidade-regime-geral', [NF]: 'nfse-base-calculo' };

const BASE = { id: '6194602ea71cbf9431c236de4409d920', versao: '0.0.1', dhFatoGerador: '2026-03-01T10:00:00-03:00', municipio: 4314902, uf: 'RS' };
const item = (o = {}) => ({ numero: 1, ncm: '24021000', cst: '000', cClassTrib: '000001', baseCalculo: 200, quantidade: 1, unidade: 'UN', ...o });
const op = (itens, o = {}) => ({ ...BASE, ...o, itens });
const NOM = { cbs: 8.4, ibsEstadual: 0.05, ibsMunicipal: 0.05 };
const D27 = '2027-03-01T10:00:00-03:00';
const mk27 = (it, o = {}) => op([{ aliquotasNominais: NOM, ...it }], { dhFatoGerador: D27, ...o });

const casos = [];
let seq = 0;
function add(grupo, slug, ramo, body, o = {}) {
  const rotas = o.rotas || [RG];
  for (const rota of rotas) {
    seq++;
    const nome = `c${String(seq).padStart(3, '0')}__${grupo}__${slug}--${ROTA_SLUG[rota]}`;
    casos.push({
      nome, grupo, ramo, rota,
      corpo: typeof body === 'string' ? body : ser(body),
      ct: o.ct === undefined ? 'application/json' : o.ct,
      rep: !!o.rep,
    });
  }
}
const AMBAS = [RG, OB];

// ---------- A. valores de baseCalculo ----------
const vals = [
  ['zero', 0], ['um-centavo', 0.01], ['meio-centavo', R('0.005')], ['tres-casas', R('1.005')], ['muitas-casas', R('0.123456789012345')],
  ['333-33', 333.33], ['um-milhao-99', 1000000.99], ['max-13-inteiros', R('9999999999999.99')], ['14-inteiros', R('99999999999999.99')],
  ['negativo-centavo', -0.01], ['negativo', -200], ['cientifica', R('2E2')], ['cientifica-pequena', R('1E-8')], ['inteiro-grande', R('123456789012345678901234567890')],
  ['string-numerica', '200'], ['string-letras', 'abc'], ['nulo', null], ['booleano', true], ['lista', [200]], ['objeto', { v: 1 }],
];
for (const [s, v] of vals) {
  add('valores', `base-${s}`, 'baseCalculo: limite numérico / @Digits / @PositiveOrZero / tipo', op([item({ baseCalculo: v })]),
    { rotas: ['zero', 'um-centavo', '333-33', 'negativo', 'muitas-casas', 'nulo', 'max-13-inteiros'].includes(s) ? AMBAS : [RG] });
}
for (const [s, v] of [['arredonda-half-even-x5', R('0.125')], ['arredonda-baixo', R('0.1249')], ['mil-e-um-centavo', 1000.01]]) {
  add('valores', `base-${s}`, 'arredondamento HALF_EVEN de 8 casas e formatação em 2', op([item({ baseCalculo: v })]));
}
// base com cst 200 (redução) para exercitar alíquota efetiva e pRedAliq
for (const b of [0, 0.01, 333.33, 1000000.99, R('9999999999999.99')]) {
  add('valores', `base-reducao-200044-${String(b).replace(/\W/g, '')}`, 'redução de alíquota (percentualReducao) com bases extremas',
    op([item({ ncm: '21069030', cst: '200', cClassTrib: '200044', baseCalculo: b })]));
}

// ---------- B. quantidade e unidade ----------
const qs = [['zero', 0], ['frac', 0.0001], ['frac5', R('0.00001')], ['milhar', 1234.5678], ['max', R('99999999999.9999')], ['12-inteiros', R('999999999999')],
  ['negativo', -1], ['nulo', null], ['ausente', undefined], ['string', '2'], ['cientifica', R('1E3')], ['inteira-grande', R('100000')]];
for (const [s, q] of qs) {
  add('quantidade', `qtd-${s}`, 'quantidade: default 1, @Digits(11,4), formatação de quantidade', op([item({ quantidade: q })]), { rotas: ['zero', 'nulo', 'ausente', 'frac'].includes(s) ? AMBAS : [RG] });
}
for (const [s, u] of [['ausente', undefined], ['nula', null], ['vazia', ''], ['seis', 'ABCDEF'], ['sete', 'ABCDEFG'], ['minuscula', 'kg'], ['kg', 'KG'], ['m3', 'M3'], ['inexistente', 'ZZ'], ['numero', 5]]) {
  add('quantidade', `unidade-${s}`, 'unidade: default UN, tamanho, domínio', op([item({ unidade: u })]));
}

// ---------- C. datas ----------
const dhs = [
  ['2024-12-31', '2024-12-31T12:00:00-03:00'], ['2025-12-31', '2025-12-31T23:59:59-03:00'], ['2026-01-01', '2026-01-01T00:00:00-03:00'],
  ['2026-06-15', '2026-06-15T08:00:00-03:00'], ['2026-12-31', '2026-12-31T23:59:59-03:00'], ['2026-12-31-utc', '2026-12-31T23:59:59Z'],
  ['2027-01-01', '2027-01-01T00:00:00-03:00'], ['2027-01-01-utc', '2027-01-01T00:00:00Z'], ['2028-12-31', '2028-12-31T10:00:00-03:00'],
  ['2029-01-01', '2029-01-01T10:00:00-03:00'], ['2030-06-01', '2030-06-01T10:00:00-03:00'], ['2032-12-31', '2032-12-31T10:00:00-03:00'],
  ['2033-01-01', '2033-01-01T10:00:00-03:00'], ['2033-12-31', '2033-12-31T23:59:59-03:00'], ['2034-01-01', '2034-01-01T00:00:00-03:00'], ['2099-01-01', '2099-01-01T00:00:00-03:00'],
  ['offset-mais14', '2026-12-31T23:59:59+14:00'], ['fracao-segundos', '2026-03-01T10:00:00.123-03:00'],
];
for (const [s, d] of dhs) {
  const ano = +d.slice(0, 4);
  const it = ano >= 2027 ? item({ aliquotasNominais: NOM }) : item();
  add('datas', `${s}-com-nominais-correto`, 'data do fato gerador: vigência de classificação/alíquotas e REG-036/037 (ano 2027)', op([it], { dhFatoGerador: d }), { rotas: ['2026-12-31', '2027-01-01', '2033-12-31', '2025-12-31'].includes(s) ? AMBAS : [RG] });
  // inverso: 2026 com nominais (REG-036) e 2027+ sem nominais (REG-037)
  const inv = ano >= 2027 ? item() : item({ aliquotasNominais: NOM });
  if (['2025-12-31', '2026-12-31', '2027-01-01', '2033-12-31', '2034-01-01'].includes(s))
    add('datas', `${s}-nominais-invertido`, ano >= 2027 ? 'REG-037 sem alíquotas nominais' : 'REG-036 alíquotas nominais antes de 2027', op([inv], { dhFatoGerador: d }), { rotas: AMBAS });
}
add('datas', 'dataHoraEmissao-deprecada', 'getFatoGeradorAplicavel: cai em dataHoraEmissao', op([item()], { dhFatoGerador: undefined, dataHoraEmissao: '2026-03-01T10:00:00-03:00' }), { rotas: AMBAS });
add('datas', 'dh-e-emissao-diferentes', 'precedência dhFatoGerador sobre dataHoraEmissao', op([item()], { dataHoraEmissao: '2030-01-01T00:00:00-03:00' }));
add('datas', 'sem-data', 'REG-021 data não informada', op([item()], { dhFatoGerador: undefined }), { rotas: AMBAS });
for (const [s, d] of [['somente-data', '2026-03-01'], ['formato-br', '01/03/2026'], ['mes-13', '2026-13-01T00:00:00-03:00'], ['dia-31-fev', '2026-02-31T00:00:00-03:00'], ['vazia', ''], ['numero', R('20260301')], ['nula', null], ['sem-offset', '2026-03-01T10:00:00'], ['espaco', '2026-03-01 10:00:00-03:00'], ['hora-25', '2026-03-01T25:00:00-03:00']])
  add('datas', `invalida-${s}`, 'deserializador de OffsetDateTime (regex + parse)', op([item()], { dhFatoGerador: d }), { rotas: ['somente-data', 'mes-13', 'nula'].includes(s) ? AMBAS : [RG] });

// ---------- D. UF e município ----------
const ufmun = { AC: 1200013, AL: 2700102, AM: 1300029, AP: 1600105, BA: 2900108, CE: 2300101, DF: 5300108, ES: 3200102, GO: 5200050, MA: 2100055, MG: 3100104, MS: 5000203, MT: 5100102, PA: 1500107, PB: 2500106, PE: 2600054, PI: 2200053, PR: 4100103, RJ: 3300100, RN: 2400109, RO: 1100015, RR: 1400027, RS: 4314902, SC: 4200051, SE: 2800100, SP: 3550308, TO: 1700251 };
const UFS = new Set(['AC','AM','BA','CE','DF','GO','MG','PA','PR','RJ','RS','SP','TO','SC']);
for (const [uf, mun] of Object.entries(ufmun)) {
  if (!UFS.has(uf)) continue;
  add('uf', `${uf}-${mun}`, 'UF e município válidos por unidade da federação (REG-018/019/020 no caminho feliz)', op([item()], { uf, municipio: mun }), { rotas: ['SP', 'DF', 'AM'].includes(uf) ? AMBAS : [RG] });
}
add('uf', 'sem-uf-deriva-do-municipio', 'uf nula: UF derivada do município', op([item()], { uf: undefined }), { rotas: AMBAS });
add('uf', 'uf-minuscula', 'validarUf com UPPER(sigla)', op([item()], { uf: 'rs' }));
add('uf', 'uf-inexistente-ZZ', 'REG-020', op([item()], { uf: 'ZZ' }), { rotas: AMBAS });
add('uf', 'uf-tres-letras', '@Size(2) em uf', op([item()], { uf: 'RSX' }), { rotas: AMBAS });
add('uf', 'uf-numero', 'tipo errado em uf', op([item()], { uf: 43 }));
add('uf', 'uf-inexistente-sem-data', 'ordem das validações: UF antes da data', op([item()], { uf: 'ZZ', dhFatoGerador: undefined }));
add('uf', 'municipio-de-outra-uf', 'REG-018', op([item()], { uf: 'SP', municipio: 4314902 }), { rotas: AMBAS });
add('uf', 'municipio-inexistente', 'REG-019', op([item()], { municipio: 1234567 }));
add('uf', 'municipio-zero', 'município 0 (limite @Min/@Max)', op([item()], { municipio: 0 }));
add('uf', 'municipio-8-digitos', '@Max 9999999', op([item()], { municipio: 12345678 }), { rotas: AMBAS });
add('uf', 'municipio-negativo', '@Min', op([item()], { municipio: -1 }));
add('uf', 'municipio-string', 'coerção de string para Long', op([item()], { municipio: '4314902' }));
add('uf', 'municipio-decimal', 'coerção de decimal para Long', op([item()], { municipio: R('4314902.5') }));
add('uf', 'municipio-nulo', '@NotNull municipio', op([item()], { municipio: null }), { rotas: AMBAS });
add('uf', 'municipio-sem-uf-inexistente', 'uf nula e município inexistente', op([item()], { uf: undefined, municipio: 1234567 }));

// ---------- E. varredura de classificações (CST x cClassTrib x tratamento) ----------
const porTr = {};
for (const c of cls) { if (c.tr === 1 || c.tr === 2) continue; if (c.ini > '2026-01-01') continue; (porTr[c.tr] = porTr[c.tr] || []).push(c); }
const REG_TIPO = new Set([22, 38, 39, 41]);
const extras = new Set(['410027', '410999', '200016', '200035', '200048', '820005', '550016', '550025', '800002', '811003', '000002', '000003', '200001']);
function itemDe(c, extra = {}) {
  const it = { numero: 1 };
  const nom = c.nom || '';
  if (c.ncm) it.ncm = c.ncm; else if (c.nbs) it.nbs = c.nbs;
  else if (nom.includes('NCM')) it.ncm = '24021000';
  else if (nom === 'NBS') it.nbs = '115012000';
  Object.assign(it, { cst: c.cst, cClassTrib: c.cc, baseCalculo: 1000, quantidade: 1, unidade: 'UN' });
  if (REG_TIPO.has(c.tr)) it.tributacaoRegular = { cst: '000', cClassTrib: '000001' };
  return Object.assign(it, extra);
}
const escolhidos = [];
for (const [tr, lista] of Object.entries(porTr)) {
  escolhidos.push(lista[0]);
  for (const c of lista.slice(1)) if (extras.has(c.cc)) escolhidos.push(c);
}
escolhidos.sort((a, b) => a.cc.localeCompare(b.cc));
for (const c of escolhidos) {
  const doc = `tratamento ${c.tr}, tipo de alíquota ${c.tipo}, CST ${c.cst}`;
  add('classificacao', `2026-${c.cst}-${c.cc}`, `varredura CST/cClassTrib em 2026: ${doc}`, op([itemDe(c)]), { rotas: c.cc.endsWith('001') ? AMBAS : [RG] });
}
// 220xxx/221xxx: alíquotas fictícias (cabeçalho warning 5) e fim de vigência 2026-01-01
for (const c of cls.filter((x) => ['220001', '220002', '220003'].includes(x.cc)))
  add('classificacao', `vigencia-fim-${c.cc}-em-2026-01-01`, 'vigência da classificação que termina em 2026-01-01 e warning 5 (CST 220)', op([itemDe(c)], { dhFatoGerador: '2026-01-01T00:00:00-03:00' }));
// 2027 por tratamento
for (const [tr, lista] of Object.entries(porTr)) {
  const c = lista[0];
  if (Number(tr) % 2 === 1 && ![9, 13, 17, 21, 23, 29, 33].includes(Number(tr))) continue;
  add('classificacao', `2027-${c.cst}-${c.cc}`, `2027 com alíquotas nominais: tratamento ${c.tr}, tipo ${c.tipo}, CST ${c.cst}`, mk27(itemDe(c)), { rotas: Number(tr) % 4 === 0 ? AMBAS : [RG] });
}
// cClassTrib que só existem para o IS (CBS inexistente) e cClassTrib/CST inconsistentes
for (const [cst, cc] of [['000', '000006'], ['100', '100001'], ['300', '300001'], ['500', '500001'], ['600', '600001'], ['999', '999999'], ['000', '000000'], ['000', '900001']])
  add('classificacao', `so-IS-ou-inexistente-${cst}-${cc}`, 'REG-005 classificação inexistente para o CBS/IBS na data', op([item({ cst, cClassTrib: cc })]), { rotas: ['100', '999'].includes(cst) ? AMBAS : [RG] });
for (const [cst, cc, ncm] of [['200', '000001', '24021000'], ['000', '200044', '21069030'], ['410', '000001', '24021000'], ['550', '200044', '21069030']])
  add('classificacao', `vinculo-${cst}-${cc}`, 'REG-006 vínculo CST x cClassTrib (só checado com NCM/NBS)', op([item({ cst, cClassTrib: cc, ncm })]));
add('classificacao', 'vinculo-sem-nomenclatura-nao-checa', 'quirk: vínculo CST x cClassTrib não é checado sem ncm/nbs', op([item({ ncm: undefined, cst: '200', cClassTrib: '000001' })]));
add('classificacao', 'cst-inexistente-777', 'REG-004 situação tributária inexistente', op([item({ cst: '777', cClassTrib: '000001' })]), { rotas: AMBAS });

// ---------- F. componentes de base de cálculo ----------
const comps = ['vProd', 'vFrete', 'vSeg', 'vOutro', 'vII', 'vIS', 'vDesc', 'vPIS', 'vCOFINS', 'vICMS', 'vICMSUFDest', 'vFCP', 'vFCPUFDest', 'vICMSMono', 'vISSQN'];
const compItem = (g, extra = {}) => item({ baseCalculo: undefined, gComponentesBC: g, ...extra });
for (const c of comps)
  add('componentes', `${c}-isolado-2026-nfe`, `ElementoBaseCalculo ${c}: composição da base (tpDoc 55, 2026, bem)`, op([compItem({ vProd: 1000, [c]: 100 })], { tpDoc: 55 }), { rotas: ['vDesc', 'vII', 'vICMS', 'vISSQN'].includes(c) ? AMBAS : [RG] });
for (const c of ['vII', 'vICMSUFDest', 'vFCPUFDest', 'vICMS'])
  add('componentes', `${c}-nfce`, `${c} em NFC-e (tpDoc 65): componente que só vale para NF-e ou bem`, op([compItem({ vProd: 1000, [c]: 100 })], { tpDoc: 65 }));
add('componentes', 'servico-nbs-vISSQN', 'natureza SERVIÇO (nbs): vISSQN subtrai, vICMS não', op([compItem({ vProd: 1000, vISSQN: 50, vICMS: 70 }, { ncm: undefined, nbs: '115012000', cst: '200', cClassTrib: '200044' })], { tpDoc: 55 }));
add('componentes', 'sem-natureza-sem-ncm-nbs', 'natureza nula não compõe elementos com natureza', op([compItem({ vProd: 1000, vICMS: 70, vDesc: 10 }, { ncm: undefined })], { tpDoc: 55 }));
add('componentes', 'todos-os-componentes', 'soma e subtração de todos', op([compItem(Object.fromEntries(comps.map((c, i) => [c, 10 * (i + 1)])))], { tpDoc: 55 }), { rotas: AMBAS });
add('componentes', 'vis-2027', 'vIS compõe a partir de 2027', mk27(compItem({ vProd: 1000, vIS: 25 }), { tpDoc: 55 }));
add('componentes', 'pis-cofins-2027-nao-compoe', 'vPIS/vCOFINS só até 2026', mk27(compItem({ vProd: 1000, vPIS: 16, vCOFINS: 76 }), { tpDoc: 55 }));
add('componentes', 'icms-2033-nao-compoe', 'vICMS só até 2032', mk27(compItem({ vProd: 1000, vICMS: 180 }), { tpDoc: 55, dhFatoGerador: '2033-02-01T10:00:00-03:00' }));
add('componentes', 'sem-tpdoc', 'REG-024 tpDoc nulo com componentes', op([compItem({ vProd: 1000 })]), { rotas: AMBAS });
for (const t of [57, 91, 1, 999]) add('componentes', `tpdoc-${t}`, 'REG-024 tpDoc diferente de 55/65 com componentes', op([compItem({ vProd: 1000 })], { tpDoc: t }));
add('componentes', 'declarada-igual', 'baseCalculo declarada igual à calculada', op([compItem({ vProd: 1000, vFrete: 50 }, { baseCalculo: 1050 })], { tpDoc: 55 }));
add('componentes', 'declarada-diverge', 'REG-034 base declarada diverge', op([compItem({ vProd: 1000, vFrete: 50 }, { baseCalculo: 1000 })], { tpDoc: 55 }), { rotas: AMBAS });
add('componentes', 'negativa-calculada', 'REG-023 base calculada negativa', op([compItem({ vProd: 10, vDesc: 100 })], { tpDoc: 55 }), { rotas: AMBAS });
add('componentes', 'objeto-vazio-legado', 'gComponentesBC vazio cai no caminho legado', op([compItem({}, { baseCalculo: 200 })], { tpDoc: 55 }));
add('componentes', 'objeto-vazio-sem-base', 'gComponentesBC vazio sem baseCalculo: REG-025', op([compItem({})], { tpDoc: 55 }));
add('componentes', 'valor-negativo', '@PositiveOrZero em componente', op([compItem({ vProd: 100, vFrete: -5 })], { tpDoc: 55 }), { rotas: AMBAS });
add('componentes', 'muitas-casas', 'arredondamento da soma dos componentes em 8 casas', op([compItem({ vProd: R('100.123456789'), vFrete: R('0.000000005') })], { tpDoc: 55 }));
add('componentes', 'nulos', 'componentes nulos são ignorados', op([compItem({ vProd: 100, vFrete: null, vDesc: null })], { tpDoc: 55 }));
add('componentes', 'com-is', 'componentes com grupo impostoSeletivo (baseIS)', mk27(compItem({ vProd: 1000, vFrete: 20 }, { impostoSeletivo: { cst: '000', cClassTrib: '000001', baseCalculo: 1020, quantidade: 1, unidade: 'VN', impostoInformado: 0 }, aliquotasNominais: { ...NOM, impostoSeletivo: { adValorem: 13, adRem: 21.3 } } }), { tpDoc: 55 }));
add('componentes', 'com-is-base-diverge', 'REG-034 base do IS declarada diverge', mk27(compItem({ vProd: 1000 }, { impostoSeletivo: { cst: '000', cClassTrib: '000001', baseCalculo: 900, quantidade: 1, unidade: 'VN' }, aliquotasNominais: { ...NOM, impostoSeletivo: { adValorem: 13, adRem: 21.3 } } }), { tpDoc: 55 }));

// ---------- G. Imposto Seletivo ----------
const IS = (o = {}) => ({ cst: '000', cClassTrib: '000001', baseCalculo: 200, quantidade: 1, unidade: 'VN', impostoInformado: 0, ...o });
const isItem = (isg, nom, o = {}) => mk27(item({ impostoSeletivo: isg, aliquotasNominais: { ...NOM, ...(nom ? { impostoSeletivo: nom } : {}) }, ...o }));
add('is', 'com-calculo-padrao', 'IS tratamento 1: ad valorem + ad rem', isItem(IS(), { adValorem: 13, adRem: 21.3 }), { rotas: AMBAS });
add('is', 'sem-aliquota-informada-ncm-sem-lei', 'REG-035 incidência sem alíquota definida em lei', isItem(IS(), null), { rotas: AMBAS });
add('is', 'sem-grupo-is-ncm-com-incidencia', 'REG-013 incidência sem grupo impostoSeletivo', mk27(item()), { rotas: AMBAS });
add('is', 'is-2026-nominais', 'REG-036 alíquota nominal de IS antes de 2027', op([item({ impostoSeletivo: IS(), aliquotasNominais: { impostoSeletivo: { adValorem: 13, adRem: 21.3 } } })]));
add('is', 'is-2026-sem-nominais', 'IS informado em 2026 sem incidência (ignorado)', op([item({ impostoSeletivo: IS() })]), { rotas: AMBAS });
for (const [s, av, ar] of [['so-ad-valorem', 13, undefined], ['so-ad-rem', undefined, 21.3], ['zeros', 0, 0], ['cem', 100, 0], ['acima-de-cem', R('100.0001'), 0], ['negativo', -1, 0], ['quatro-casas', R('12.3456'), 5], ['cinco-casas', R('12.34567'), 5], ['adrem-grande', 13, R('99999999.999999')], ['adrem-negativo', 13, -0.5]])
  add('is', `aliq-${s}`, 'validação e cálculo das alíquotas nominais do IS', isItem(IS(), { ...(av === undefined ? {} : { adValorem: av }), ...(ar === undefined ? {} : { adRem: ar }) }), { rotas: ['so-ad-valorem', 'so-ad-rem', 'acima-de-cem'].includes(s) ? AMBAS : [RG] });
add('is', 'adrem-sem-unidade', 'REG-023 adRem informado sem unidade', isItem(IS({ unidade: undefined }), { adValorem: 13, adRem: 21.3 }), { rotas: AMBAS });
add('is', 'unidade-diferente-da-base', 'unidade do IS diferente da do banco', isItem(IS({ unidade: 'KG' }), { adValorem: 13, adRem: 21.3 }));
for (const q of [0, 10, 1000.5, R('0.0001'), null, -1])
  add('is', `quantidade-is-${String(q).replace(/\W/g, '')}`, 'quantidade do IS (não a do item) entra no ad rem', isItem(IS({ quantidade: q }), { adValorem: 13, adRem: 21.3 }), { rotas: q === 10 || q === null ? AMBAS : [RG] });
for (const [s, ii, bc, bcis] of [['ii-10-base-consistente', 10, 210, 200], ['ii-10-base-ausente', 10, undefined, 200], ['ii-10-base-inconsistente', 10, 200, 200], ['ii-ausente-base-ausente', undefined, undefined, 200], ['ii-ausente-base-menor', undefined, 100, 200], ['ii-ausente-base-maior', undefined, 500, 200], ['ii-negativo', -5, 195, 200], ['bcis-ausente', 0, 200, undefined], ['bcis-zero', 0, 0, 0], ['ii-centavos', R('0.05'), R('200.05'), 200]])
  add('is', `base-${s}`, 'validarBaseCalculoLegado: REG-023/025/026/027 e derivação da base', isItem(IS({ impostoInformado: ii, baseCalculo: bcis }), { adValorem: 13, adRem: 21.3 }, { baseCalculo: bc }), { rotas: ['ii-10-base-ausente', 'ii-10-base-inconsistente', 'ii-ausente-base-menor'].includes(s) ? AMBAS : [RG] });
for (const [cst, cc, tr] of [['000', '000001', 1], ['000', '000002', 1], ['000', '000006', 1], ['200', '200001', 2], ['200', '200008', 2], ['100', '100001', 2], ['300', '300001', 2], ['400', '400001', 2], ['500', '500001', 2], ['600', '600001', 2], ['000', '999999', 0], ['999', '000001', 0], ['410', '410001', 0]])
  add('is', `cst-${cst}-${cc}`, `CST/classificação do próprio grupo IS (tributo 1, tratamento ${tr || 'inexistente'})`, isItem(IS({ cst, cClassTrib: cc }), { adValorem: 13, adRem: 21.3 }), { rotas: ['100', '999'].includes(cst) || cc === '200001' ? AMBAS : [RG] });
for (const [s, ncm, nbs] of [['cigarro-24022000', '24022000', undefined], ['bebida-22030000', '22030000', undefined], ['veiculo-87032100', '87032100', undefined], ['mineral-26011100', '26011100', undefined], ['ncm-sem-incidencia', '10063011', undefined], ['servico-nbs', undefined, '115012000'], ['aeronave-88026000', '88026000', undefined]])
  add('is', `ncm-${s}`, 'incidência do IS por NCM/NBS (prefixo mais longo, exceções)', isItem(IS(), { adValorem: 13, adRem: 21.3 }, { ncm, nbs }), { rotas: ['veiculo-87032100', 'ncm-sem-incidencia'].includes(s) ? AMBAS : [RG] });
for (const t of [55, 65, 57, 91, 62])
  add('is', `tpdoc-${t}`, 'REG-032 IS fora de NF-e/NFC-e', { ...isItem(IS(), { adValorem: 13, adRem: 21.3 }), tpDoc: t });
add('is', 'grupo-sem-cst', 'IS sem cst (validação)', isItem(IS({ cst: undefined }), { adValorem: 13, adRem: 21.3 }), { rotas: AMBAS });
add('is', 'grupo-sem-base', 'IS sem baseCalculo (validação)', isItem(IS({ baseCalculo: undefined }), { adValorem: 13, adRem: 21.3 }), { rotas: AMBAS });
add('is', 'grupo-cclass-curto', 'IS com cClassTrib de 5 dígitos', isItem(IS({ cClassTrib: '00001' }), { adValorem: 13, adRem: 21.3 }));
add('is', 'grupo-nulo', 'impostoSeletivo: null', mk27(item({ impostoSeletivo: null })));
add('is', 'is-multiplos-itens', 'dois itens, um com IS e um sem', op([item({ impostoSeletivo: IS(), aliquotasNominais: { ...NOM, impostoSeletivo: { adValorem: 13, adRem: 21.3 } } }), item({ numero: 2, ncm: '10063011', aliquotasNominais: NOM })], { dhFatoGerador: D27 }), { rotas: AMBAS });
add('is', 'total-is-2-itens', 'ISTot soma de dois itens com IS', op([item({ impostoSeletivo: IS(), aliquotasNominais: { ...NOM, impostoSeletivo: { adValorem: 13, adRem: 21.3 } } }), item({ numero: 2, impostoSeletivo: IS({ baseCalculo: 333.33 }), baseCalculo: 333.33, aliquotasNominais: { ...NOM, impostoSeletivo: { adValorem: 7.5, adRem: 0 } } })], { dhFatoGerador: D27 }));

// ---------- H. compra governamental ----------
const gov = (e, o = 1) => ({ tpEnteGov: e, ...(o === undefined ? {} : { tpOperGov: o }) });
const GN = { cbs: 1, ibsEstadual: 2, ibsMunicipal: 3 };
const govOp = (g, data, base = 1000) => op([item({ cst: '000', cClassTrib: '000001', ncm: '10063011', baseCalculo: base, aliquotasNominais: data >= '2027' ? GN : undefined })], { gCompraGov: g, dhFatoGerador: `${data}-03-01T10:00:00-03:00` });
for (const e of [1, 2, 3, 4, 5, 6])
  for (const ano of ['2026', '2029', '2033'].concat([1, 2, 4].includes(e) ? ['2027'] : []))
    add('compragov', `ente${e}-${ano}`, `compra governamental ente ${e}: pTransferenciaCBS em ${ano}, efetiva x bruta`, govOp(gov(e), ano), { rotas: ano === '2029' && e <= 4 ? AMBAS : [RG] });
for (const o of [1, 2, 3, 4, 5, 0, 6]) add('compragov', `tpoper-${o}`, 'tpOperGov 1..5 e fora do domínio', govOp(gov(2, o), '2029'));
add('compragov', 'sem-tpoper', 'tpOperGov omitido', govOp(gov(1, undefined), '2029'));
for (const [s, g] of [['ente-0', gov(0)], ['ente-7', gov(7)], ['ente-texto', gov('A')], ['ente-nulo', { tpEnteGov: null }], ['sem-ente', { tpOperGov: 1 }], ['ente-string-num', gov('2')], ['ente-decimal', gov(R('2.5'))], ['objeto-vazio', {}], ['nulo', null]])
  add('compragov', `invalido-${s}`, 'enum TipoEnteGovernamental / @NotNull', govOp(g, '2029'), { rotas: ['ente-7', 'sem-ente'].includes(s) ? AMBAS : [RG] });
for (const e of [1, 2, 4]) for (const b of [0, 333.33, R('1000000.99')])
  add('compragov', `ente${e}-base-${String(b).replace(/\W/g, '')}`, 'compra governamental com bases extremas (soma sem reescalar)', govOp(gov(e), '2030', b));
add('compragov', 'com-reducao-cst200', 'compra gov + alíquota reduzida (gRed / pRedutor)', op([item({ ncm: '21069030', cst: '200', cClassTrib: '200044', aliquotasNominais: GN, baseCalculo: 1000 })], { gCompraGov: gov(2), dhFatoGerador: '2029-03-01T10:00:00-03:00' }));
add('compragov', 'com-tributacao-regular', 'compra gov com tributacaoRegular (zerarValores)', op([item({ cst: '550', cClassTrib: '550001', ncm: '24021000', aliquotasNominais: GN, baseCalculo: 1000, tributacaoRegular: { cst: '000', cClassTrib: '000001' } })], { gCompraGov: gov(2), dhFatoGerador: '2029-03-01T10:00:00-03:00' }));
add('compragov', 'cst410-sem-grupo', 'compra gov em CST sem grupo IBS/CBS', op([item({ cst: '410', cClassTrib: '410001', aliquotasNominais: GN })], { gCompraGov: gov(1), dhFatoGerador: '2029-03-01T10:00:00-03:00' }));
add('compragov', 'dois-itens', 'compra gov com 2 itens (totais)', op([item({ aliquotasNominais: GN }), item({ numero: 2, baseCalculo: 500, aliquotasNominais: GN })], { gCompraGov: gov(4), dhFatoGerador: '2030-03-01T10:00:00-03:00' }), { rotas: AMBAS });

// ---------- I. suspensão, desoneração, diferimento, redução ----------
const trg = (cst, cc) => ({ cst, cClassTrib: cc });
for (const [s, tr] of [['550001-reg-000', trg('000', '000001')], ['550001-reg-200', trg('200', '200025')], ['550001-reg-550', trg('550', '550001')], ['550001-reg-inexistente', trg('000', '999999')], ['550001-reg-sem-cst', { cClassTrib: '000001' }], ['550001-reg-410', trg('410', '410001')], ['550001-reg-200044', trg('200', '200044')], ['550001-reg-nulo', null], ['550001-reg-curta', trg('00', '000001')]])
  add('desoneracao', s, 'exige grupo de desoneração: REG-009/010/012 e troca de CST/cClassTrib', op([item({ cst: '550', cClassTrib: '550001', baseCalculo: 1000, tributacaoRegular: tr })]), { rotas: ['550001-reg-000', '550001-reg-550', '550001-reg-sem-cst'].includes(s) ? AMBAS : [RG] });
for (const cc of ['550002', '550016', '550023', '200022', '200024'])
  add('desoneracao', `${cc}-reg-000`, `tratamento com exige-desoneração (${cc})`, op([item({ cst: cc.slice(0, 3), cClassTrib: cc, ncm: '24021000', baseCalculo: 1000, tributacaoRegular: trg('000', '000001') })]));
add('desoneracao', '550001-2027', 'suspensão em 2027 com nominais', mk27(item({ cst: '550', cClassTrib: '550001', baseCalculo: 1000, tributacaoRegular: trg('000', '000001') })), { rotas: AMBAS });
add('desoneracao', 'regular-informada-sem-exigir', 'REG-022 (código morto): tributacaoRegular informada sem ser exigida', op([item({ tributacaoRegular: trg('000', '000001') })]));
add('desoneracao', 'regular-informada-com-tpdoc', 'tributacaoRegular informada com tpDoc: valida vínculo com o tipo de DFe', op([item({ tributacaoRegular: trg('000', '000001') })], { tpDoc: 55 }));
add('desoneracao', 'regular-com-compra-gov', 'tributacaoRegular + compra governamental 2029', op([item({ cst: '550', cClassTrib: '550001', aliquotasNominais: GN, baseCalculo: 1000, tributacaoRegular: trg('200', '200044') })], { gCompraGov: gov(4), dhFatoGerador: '2029-03-01T10:00:00-03:00' }));
for (const b of [0, 0.01, 333.33, 1000000.99])
  add('diferimento', `510001-base-${String(b).replace(/\W/g, '')}`, 'diferimento: vDif subtraído duas vezes e piso 0 (CST 510)', op([item({ cst: '510', cClassTrib: '510001', baseCalculo: b })]), { rotas: b === 333.33 ? AMBAS : [RG] });
add('diferimento', '515001-2026', 'diferimento com redução (CST 515)', op([item({ cst: '515', cClassTrib: '515001', ncm: '24021000', baseCalculo: 1000 })]));
add('diferimento', '510001-2027', 'diferimento em 2027 com nominais', mk27(item({ cst: '510', cClassTrib: '510001', baseCalculo: 1000 })));
add('diferimento', '510001-compra-gov', 'diferimento com compra governamental', op([item({ cst: '510', cClassTrib: '510001', aliquotasNominais: GN })], { gCompraGov: gov(2), dhFatoGerador: '2029-03-01T10:00:00-03:00' }));
for (const b of [0, 333.33, 1000000.99])
  add('reducao', `222001-metade-${String(b).replace(/\W/g, '')}`, 'redução de base baseCalculoInformada*0.5 (tratamento 17)', op([item({ ncm: undefined, nbs: '115012000', cst: '222', cClassTrib: '222001', baseCalculo: b })]));
for (const [cc, nbs] of [['200044', '115012000'], ['200038', '111051000']])
  add('reducao', `nbs-${cc}`, 'alíquota reduzida por NBS', op([item({ ncm: undefined, nbs, cst: '200', cClassTrib: cc })]));
add('reducao', '410019-base-zero', 'base multiplicada por (1-100/100): item sem grupo IBS/CBS', op([item({ cst: '410', cClassTrib: '410019' })]), { rotas: AMBAS });
add('monofasia', '620001-uniforme-setorial', 'CAL-007 ajuste incondicional em monofasia', op([item({ cst: '620', cClassTrib: '620001', baseCalculo: undefined, quantidade: 1000, unidade: 'LT' })]), { rotas: AMBAS });
add('monofasia', '620001-2027', 'monofasia em 2027 com nominais', mk27(item({ cst: '620', cClassTrib: '620001', quantidade: 1000, unidade: 'LT' })));
add('monofasia', '620007-zera-tudo', 'tratamento 42 zera alíquota, base e tributo', op([item({ cst: '620', cClassTrib: '620007' })]));
add('suspensao', '2026-warning-5-cst010', 'warning 5: CST 010 em 2026', op([item({ ncm: undefined, nbs: '115012000', cst: '010', cClassTrib: '010001' })]), { rotas: AMBAS });
add('suspensao', '2025-cst221-sem-warning', 'CST 221 em 2025 (antes de 2026): sem warning 5', op([item({ cst: '221', cClassTrib: '221002' })], { dhFatoGerador: '2025-12-31T10:00:00-03:00' }));
add('suspensao', 'cst220-2027-warning-6', 'warning 6 prevalece sobre 5 em 2027', mk27(item({ cst: '220', cClassTrib: '220001' })));

// ---------- J. múltiplos itens ----------
const n = (k, o = {}) => Array.from({ length: k }, (_, i) => item({ numero: i + 1, baseCalculo: 10 + i, ...o }));
for (const k of [2, 3, 5, 10, 25, 50, 100, 200])
  add('itens', `${k}-itens-iguais`, 'totais e ordenação de muitos itens (parallelStream + sorted)', op(n(k)), { rotas: k <= 10 ? AMBAS : [RG], rep: k === 5 });
add('itens', 'itens-mistos-cst', 'itens com tratamentos distintos no mesmo documento', op([item(), item({ numero: 2, ncm: '21069030', cst: '200', cClassTrib: '200044' }), item({ numero: 3, cst: '410', cClassTrib: '410001' }), item({ numero: 4, cst: '510', cClassTrib: '510001' }), item({ numero: 5, ncm: undefined, nbs: '115012000', cst: '222', cClassTrib: '222001' })]), { rotas: AMBAS });
add('itens', 'numeros-fora-de-ordem', 'ordenação por numero na saída', op([item({ numero: 3 }), item({ numero: 1, baseCalculo: 5 }), item({ numero: 2, baseCalculo: 7 })]), { rotas: AMBAS });
add('itens', 'numero-duplicado', 'dois itens com o mesmo numero', op([item(), item({ baseCalculo: 7 })]), { rotas: AMBAS });
add('itens', 'numero-zero', '@Min(1) em numero', op([item({ numero: 0 })]), { rotas: AMBAS });
add('itens', 'numero-grande', '@Max 9999999 em numero', op([item({ numero: 10000000 })]));
add('itens', 'numero-negativo', '@Min em numero', op([item({ numero: -1 })]));
add('itens', 'numero-ausente', 'numero obrigatório', op([item({ numero: undefined })]), { rotas: AMBAS });
add('itens', 'um-invalido-entre-validos', 'qual erro prevalece: item 2 inválido', op([item(), item({ numero: 2, cClassTrib: '999999' }), item({ numero: 3 })]), { rotas: AMBAS, rep: true });
add('itens', 'dois-invalidos-erros-distintos', 'qual exceção sobe com dois itens inválidos (404 x 422)', op([item({ numero: 1, ncm: '99999999' }), item({ numero: 2, cst: '550', cClassTrib: '550001' }), item({ numero: 3, cClassTrib: '999999' })]), { rotas: AMBAS, rep: true });
add('itens', 'dois-invalidos-validacao', 'dois itens com violações de bean validation', op([item({ numero: 1, cst: '00' }), item({ numero: 2, cClassTrib: 'ABCDEF' })]), { rotas: AMBAS, rep: true });
add('itens', 'tres-invalidos-ordem-invertida', 'itens inválidos com numero decrescente', op([item({ numero: 9, ncm: '99999999' }), item({ numero: 5, nbs: '999999999', ncm: undefined }), item({ numero: 1, cClassTrib: '999999' })]), { rotas: AMBAS, rep: true });
add('itens', 'total-soma-nao-arredondada', 'total soma escala 8 sem arredondar e só então formata', op([item({ baseCalculo: 0.01 }), item({ numero: 2, baseCalculo: 0.01 }), item({ numero: 3, baseCalculo: 0.01 })]), { rotas: AMBAS });
add('itens', 'itens-2027-com-is-misto', 'documento 2027 com itens com e sem IS', op([item({ aliquotasNominais: NOM, ncm: '10063011' }), item({ numero: 2, aliquotasNominais: { ...NOM, impostoSeletivo: { adValorem: 13, adRem: 21.3 } }, impostoSeletivo: IS() })], { dhFatoGerador: D27 }), { rotas: AMBAS });

// ---------- K. NCM / NBS ----------
for (const [s, o] of [['ncm-4-digitos', { ncm: '2402' }], ['ncm-7-digitos', { ncm: '2402100' }], ['ncm-9-digitos', { ncm: '240210000' }], ['ncm-letras', { ncm: 'ABCDEFGH' }], ['ncm-inexistente', { ncm: '99999999' }], ['ncm-vazio', { ncm: '' }], ['ncm-espacos', { ncm: ' 24021000 ' }], ['ncm-pontuada', { ncm: '2402.10.00' }], ['ncm-numero', { ncm: R('24021000') }], ['ncm-nulo', { ncm: null }], ['ncm-e-nbs', { nbs: '115012000' }], ['nbs-sem-ncm', { ncm: undefined, nbs: '115012000' }], ['nbs-inexistente', { ncm: undefined, nbs: '999999999' }], ['nbs-8-digitos', { ncm: undefined, nbs: '11501200' }], ['nbs-10-digitos', { ncm: undefined, nbs: '1150120000' }], ['nbs-pontuada', { ncm: undefined, nbs: '1.1501.20.00' }], ['nbs-vazio', { ncm: undefined, nbs: '' }], ['nenhum', { ncm: undefined }], ['ncm-vazio-e-nbs-vazio', { ncm: '', nbs: '' }], ['ncm-so-zeros', { ncm: '00000000' }], ['ncm-capitulo-valido-01', { ncm: '01012100' }]])
  add('nomenclatura', s, 'REG-001/002/003, nomenclatura NCM/NBS e aplicabilidade', op([item(o)]), { rotas: ['ncm-inexistente', 'ncm-e-nbs', 'nbs-inexistente', 'nenhum'].includes(s) ? AMBAS : [RG] });
for (const [s, t, o] of [['ncm-nfe', 55, { ncm: '21069030', cst: '200', cClassTrib: '200044' }], ['nbs-nfe-rejeita', 55, { ncm: undefined, nbs: '115012000', cst: '200', cClassTrib: '200044' }], ['nbs-nfse', 91, { ncm: undefined, nbs: '115012000', cst: '200', cClassTrib: '200044' }], ['ncm-nfse-rejeita', 91, { ncm: '21069030', cst: '200', cClassTrib: '200044' }], ['sem-nomenclatura-nfe', 55, { ncm: undefined }], ['sem-nomenclatura-nfce', 65, { ncm: undefined }], ['ncm-cte', 57, {}], ['tpdoc-inexistente-999', 999, {}], ['tpdoc-zero', 0, {}], ['tpdoc-negativo', -1, {}], ['tpdoc-abi-77', 77, {}], ['tpdoc-dere-94', 94, {}], ['tpdoc-string', '55', {}], ['tpdoc-decimal', R('55.5'), {}]])
  add('nomenclatura', `tpdoc-${s}`, 'tipo de DFe: REG-028/029/030/031/033 e CAL-007 (NF-e ABI, DERE)', op([item(o)], { tpDoc: t }), { rotas: ['ncm-nfe', 'tpdoc-abi-77', 'tpdoc-dere-94', 'sem-nomenclatura-nfe'].includes(s) ? AMBAS : [RG] });

// ---------- L. validação de entrada e JSON ----------
const V = (slug, ramo, body, rotas = AMBAS, o = {}) => add('validacao', slug, ramo, body, { rotas, ...o });
V('sem-id', 'id obrigatório', op([item()], { id: undefined }));
V('sem-versao', 'versao obrigatória', op([item()], { versao: undefined }));
V('sem-municipio', 'municipio obrigatório', op([item()], { municipio: undefined }));
V('sem-itens', 'itens obrigatório', { ...BASE });
V('itens-vazio', '@NotEmpty itens', op([]));
V('itens-nulo', 'itens nulo', { ...BASE, itens: null });
V('itens-objeto', 'itens como objeto', { ...BASE, itens: item() });
V('itens-string', 'itens como string', { ...BASE, itens: 'x' });
V('item-vazio', 'item vazio: todos os obrigatórios', op([{}]));
V('item-nulo', 'item nulo na lista', op([null]));
V('item-numero-string', 'numero string "1"', op([item({ numero: '1' })]), [RG]);
V('item-numero-decimal', 'numero decimal', op([item({ numero: R('1.5') })]), [RG]);
V('item-sem-cst', 'cst obrigatório', op([item({ cst: undefined })]));
V('item-sem-cclasstrib', 'cClassTrib obrigatório', op([item({ cClassTrib: undefined })]));
for (const [s, v] of [['cst-2-digitos', '00'], ['cst-4-digitos', '0001'], ['cst-letras', 'ABC'], ['cst-numero', R('0')], ['cst-vazio', ''], ['cst-com-espaco', '00 '], ['cst-unicode', '０００']])
  V(s, '@Size(3) + @Pattern(\\d+) em cst', op([item({ cst: v })]), s === 'cst-2-digitos' || s === 'cst-letras' ? AMBAS : [RG]);
for (const [s, v] of [['cclasstrib-5', '00001'], ['cclasstrib-7', '0000011'], ['cclasstrib-letras', '00000A'], ['cclasstrib-numero', R('1')], ['cclasstrib-vazio', '']])
  V(s, '@Size(6) + @Pattern em cClassTrib', op([item({ cClassTrib: v })]), s === 'cclasstrib-5' ? AMBAS : [RG]);
V('multiplas-violacoes-ordem', 'ordem das violações do Hibernate Validator (não determinística)', op([item({ cst: '0', cClassTrib: '1', baseCalculo: -1, quantidade: -1, numero: 0 })], { id: undefined, versao: undefined, municipio: null }), AMBAS, { rep: true });
V('multiplas-violacoes-aninhadas', 'violações aninhadas (IS e aliquotasNominais)', op([item({ impostoSeletivo: { cst: '0', quantidade: -1, impostoInformado: -1 }, aliquotasNominais: { cbs: -1, ibsEstadual: 101, ibsMunicipal: R('1.00001'), impostoSeletivo: { adValorem: -2, adRem: -3 } } })]), AMBAS, { rep: true });
V('multiplas-violacoes-compgov', 'violações em gCompraGov e itens', op([item({ cst: 'XX' })], { gCompraGov: {}, uf: 'RSX' }), AMBAS, { rep: true });
V('aliquotas-nominais-cem', 'aliquotasNominais no limite 100.00', mk27(item({ aliquotasNominais: { cbs: 100, ibsEstadual: 100, ibsMunicipal: 100 } })), [RG]);
V('aliquotas-nominais-acima', 'aliquotasNominais acima de 100.00', mk27(item({ aliquotasNominais: { cbs: R('100.01'), ibsEstadual: 0, ibsMunicipal: 0 } })), [RG]);
V('aliquotas-nominais-zero', 'aliquotasNominais zeradas', mk27(item({ aliquotasNominais: { cbs: 0, ibsEstadual: 0, ibsMunicipal: 0 } })), AMBAS);
V('aliquotas-nominais-parciais', 'REG-037 só cbs informado', mk27(item({ aliquotasNominais: { cbs: 8.4 } })), AMBAS);
V('aliquotas-nominais-vazias', 'aliquotasNominais objeto vazio', mk27(item({ aliquotasNominais: {} })), AMBAS);
V('aliquotas-nominais-5-casas', '@Digits(3,4) em aliquota', mk27(item({ aliquotasNominais: { cbs: R('8.40001'), ibsEstadual: 0.05, ibsMunicipal: 0.05 } })), [RG]);
V('aliquotas-nominais-so-ibs', 'só ibsEstadual/ibsMunicipal sem cbs', mk27(item({ aliquotasNominais: { ibsEstadual: 0.05, ibsMunicipal: 0.05 } })), [RG]);
V('aliquotas-nominais-cst410', 'nominais em CST sem grupo IBS/CBS (2027)', mk27(item({ cst: '410', cClassTrib: '410001', aliquotasNominais: { cbs: 8.4 } })), [RG]);
V('campo-desconhecido', 'campo desconhecido ignorado (fail-on-unknown=false)', { ...op([item({ extra: 1 })]), campoNovo: { a: 1 } }, [RG]);
V('campos-case-errado', 'nomes de campo com caixa errada são ignorados', { ID: 'x', Versao: '1', Municipio: 1, ...op([item()], { id: undefined, versao: undefined, municipio: undefined }) }, [RG]);
V('id-gigante', 'string gigante em id (10 mil caracteres)', op([item()], { id: 'a'.repeat(10000) }), [RG]);
V('id-gigante-100k', 'string gigante em id (200 mil caracteres)', op([item()], { id: 'b'.repeat(200000) }), [RG]);
V('unidade-gigante', 'string gigante em unidade', op([item({ unidade: 'U'.repeat(5000) })]), [RG]);
V('ncm-gigante', 'string gigante em ncm', op([item({ ncm: '2'.repeat(5000) })]), [RG]);
V('id-vazio', 'id vazio', op([item()], { id: '' }), [RG]);
V('id-unicode', 'id com unicode e caracteres de controle', op([item()], { id: 'ação-\u0000-\u202e-😀' }), [RG]);
V('versao-numero', 'versao como número', op([item()], { versao: R('1') }), [RG]);
V('uf-e-municipio-nulos', 'uf e municipio nulos', op([item()], { uf: null, municipio: null }), AMBAS);
V('profundidade', 'objeto aninhado profundo em campo desconhecido', { ...op([item()]), x: JSON.parse('{"a":'.repeat(50) + '1' + '}'.repeat(50)) }, [RG]);
V('numero-gigante-literal', 'literal numérico com 400 dígitos em baseCalculo', `{"id":"x","versao":"1","dhFatoGerador":"2026-03-01T10:00:00-03:00","municipio":4314902,"uf":"RS","itens":[{"numero":1,"cst":"000","cClassTrib":"000001","baseCalculo":${'9'.repeat(400)}}]}`, [RG]);
V('numero-expoente-enorme', 'expoente enorme em baseCalculo', `{"id":"x","versao":"1","dhFatoGerador":"2026-03-01T10:00:00-03:00","municipio":4314902,"uf":"RS","itens":[{"numero":1,"cst":"000","cClassTrib":"000001","baseCalculo":1E999999}]}`, [RG]);
// JSON inválido e variações de corpo/Content-Type
const J = (slug, ramo, corpo, o = {}) => add('json', slug, ramo, corpo, { rotas: AMBAS, ...o });
J('vazio', 'corpo vazio (HttpMessageNotReadable: Required request body is missing)', '');
J('so-espacos', 'corpo só com espaços', '   \n');
J('abre-chave', 'JSON truncado', '{');
J('truncado-no-meio', 'JSON truncado no meio de um item', '{"id":"x","versao":"1","itens":[{"numero":1,"cst":"0');
J('virgula-final', 'vírgula sobrando', '{"id":"x","versao":"1","itens":[],}');
J('aspas-simples', 'aspas simples', "{'id':'x'}");
J('sem-aspas-chave', 'chave sem aspas', '{id:"x"}');
J('nulo', 'corpo null', 'null');
J('lista-vazia', 'corpo [] no lugar de objeto', '[]');
J('lista-de-objetos', 'corpo lista de operações', `[${ser(op([item()]))}]`);
J('numero', 'corpo número', '42');
J('string', 'corpo string', '"texto"');
J('booleano', 'corpo true', 'true');
J('bom', 'BOM UTF-8 antes do JSON', '\uFEFF' + ser(op([item()])));
J('duas-raizes', 'dois objetos JSON seguidos', ser(op([item()])) + ser(op([item()])), { rotas: [RG] });
J('chave-duplicada', 'chave duplicada (última vence?)', '{"id":"a","id":"b","versao":"1","dhFatoGerador":"2026-03-01T10:00:00-03:00","municipio":4314902,"uf":"RS","itens":[{"numero":1,"ncm":"24021000","cst":"000","cClassTrib":"000001","baseCalculo":200},{"numero":1}],"itens":[{"numero":1,"ncm":"24021000","cst":"000","cClassTrib":"000001","baseCalculo":200}]}', { rotas: [RG] });
J('comentario', 'comentário em JSON', '{"id":"x" /* c */}', { rotas: [RG] });
J('nan', 'NaN em número', '{"id":"x","versao":"1","itens":[{"numero":1,"baseCalculo":NaN}]}', { rotas: [RG] });
J('xml', 'XML com Content-Type JSON', '<a/>', { rotas: [RG] });
J('utf8-invalido', 'bytes inválidos', Buffer.from([0x7b, 0x22, 0xff, 0xfe, 0x22, 0x3a, 0x31, 0x7d]).toString('latin1'), { rotas: [RG] });
J('content-type-texto', 'Content-Type text/plain (415)', ser(op([item()])), { ct: 'text/plain', rotas: AMBAS });
J('content-type-xml', 'Content-Type application/xml', ser(op([item()])), { ct: 'application/xml', rotas: [RG] });
J('content-type-ausente', 'sem Content-Type', ser(op([item()])), { ct: null, rotas: [RG] });
J('content-type-json-charset', 'application/json; charset=utf-8', ser(op([item()])), { ct: 'application/json; charset=utf-8', rotas: [RG] });
J('content-type-json-latin1', 'application/json; charset=ISO-8859-1 com acento', ser(op([item()], { id: 'ação' })), { ct: 'application/json; charset=ISO-8859-1', rotas: [RG] });
J('content-type-form', 'application/x-www-form-urlencoded', 'id=x&versao=1', { ct: 'application/x-www-form-urlencoded', rotas: [RG] });
J('content-type-problem', 'application/problem+json', ser(op([item()])), { ct: 'application/problem+json', rotas: [RG] });

// ---------- M. NFS-e base-calculo ----------
const N = (slug, ramo, body, o = {}) => add('nfse', slug, ramo, body, { rotas: [NF], ...o });
const nf = (o) => ({ anoFatoGerador: 2026, valorServico: 1000, ...o });
N('basico-2026', 'caminho feliz 2026', nf({}));
N('todos-campos', 'subtração de todos os descontos', nf({ descontoIncondicional: 10.5, vCalcReeRepRes: 5, vCalcDedRedIBSCBS: 4.25, iss: 50, pis: 16.5, cofins: 76 }), { rep: true });
for (const a of [1, 2025, 2026, 2027, 2028, 2032, 2033, 2034, 2099, 0, -1, 99999999999])
  N(`ano-${a}`, 'limites de ano: <2026, >=2027 (PIS/COFINS), >=2033 (ISS)', nf({ anoFatoGerador: a }));
for (const a of [2026, 2027, 2032, 2033, 2040]) {
  N(`ano-${a}-pis`, 'PIS por ano', nf({ anoFatoGerador: a, pis: 10 }));
  N(`ano-${a}-cofins`, 'COFINS por ano', nf({ anoFatoGerador: a, cofins: 10 }));
  N(`ano-${a}-iss`, 'ISS por ano', nf({ anoFatoGerador: a, iss: 10 }));
}
N('2033-iss-e-pis', 'PIS/COFINS antes de ISS', nf({ anoFatoGerador: 2033, iss: 3, pis: 1 }));
N('2033-pis-cofins-zero-iss', 'compareTo zero com 0.00', nf({ anoFatoGerador: 2027, pis: R('0.00'), cofins: R('0.000') }));
for (const [s, v] of [['zero', 0], ['negativo', -5], ['centavo', 0.01], ['muitas-casas', R('0.123456789')], ['cientifica-pequena', R('0.0000001')], ['cientifica-grande', R('1E+3')], ['enorme', R('1E+30')], ['inteiro-grande', R('123456789012345678901234567890.123')], ['string', '100.50'], ['string-letras', 'abc'], ['nulo', null], ['booleano', false], ['lista', [1]]])
  N(`valor-${s}`, 'valorServico: @Positive, coerção e escala da subtração', nf({ valorServico: v }));
N('sem-valor', 'valorServico obrigatório', { anoFatoGerador: 2026 });
N('sem-ano', 'anoFatoGerador obrigatório', { valorServico: 100 });
N('vazio', 'objeto vazio: duas violações em ordem variável', {}, { rep: true });
N('ano-string', 'coerção "2026"', nf({ anoFatoGerador: '2026' }));
N('ano-decimal', 'coerção 2026.5 truncada', nf({ anoFatoGerador: R('2026.5') }));
N('ano-nulo', 'anoFatoGerador nulo', nf({ anoFatoGerador: null }));
for (const c of ['descontoIncondicional', 'vCalcReeRepRes', 'vCalcDedRedIBSCBS', 'iss', 'pis', 'cofins']) {
  N(`${c}-nulo`, 'NPE com campo nulo explícito (500) ou aceito', nf({ [c]: null }));
  N(`${c}-negativo`, '@PositiveOrZero', nf({ [c]: -5 }));
}
N('desconto-igual-valor', 'base exatamente zero', nf({ valorServico: 100, descontoIncondicional: 100 }));
N('desconto-maior-que-valor', 'base negativa (400)', nf({ valorServico: 10, descontoIncondicional: 50 }));
N('escala-1500-menos-15', 'escala da subtração: 1.500 - 1.5', nf({ valorServico: R('1.500'), iss: R('1.5') }));
N('escala-1-50', 'escala 1.50 - 1.50', nf({ valorServico: R('1.50'), iss: R('1.50') }));
N('iss-pequeno', 'iss 0.005 sobre 100', nf({ valorServico: 100, iss: R('0.005') }));
N('campo-desconhecido', 'campo desconhecido ignorado', nf({ foo: 1 }));
N('json-invalido', 'JSON inválido', '{', { ct: 'application/json' });
N('corpo-vazio', 'corpo vazio', '');
N('corpo-lista', 'corpo lista', '[]');
N('corpo-nulo', 'corpo null', 'null');
N('content-type-texto', 'Content-Type text/plain', ser(nf({})), { ct: 'text/plain' });
N('sem-content-type', 'sem Content-Type', ser(nf({})), { ct: null });
N('string-gigante-em-campo-desconhecido', '200 mil caracteres em campo extra', nf({ x: 'c'.repeat(200000) }));
N('numero-gigante', 'literal de 400 dígitos', `{"anoFatoGerador":2026,"valorServico":${'9'.repeat(400)}}`);
N('expoente-enorme', 'expoente enorme', `{"anoFatoGerador":2026,"valorServico":1E999999}`);
N('2027-pis-zero-decimal', 'PIS 0 como 0.0', nf({ anoFatoGerador: 2027, pis: R('0.0') }));

// ---------- enxugamento determinístico por grupo (alvo de tamanho do corpus) ----------
const ALVO = { valores: 28, quantidade: 20, datas: 34, uf: 26, classificacao: 74, componentes: 38, is: 55, compragov: 40, desoneracao: 18, diferimento: 8, reducao: 7, monofasia: 4, suspensao: 4, itens: 34, nomenclatura: 34, validacao: 56, json: 34, nfse: 52 };
const removidos = new Set();
for (const [g, alvo] of Object.entries(ALVO)) {
  const doGrupo = casos.filter((c) => c.grupo === g);
  let excesso = doGrupo.length - alvo;
  if (excesso <= 0) continue;
  const prefer = (c) => (c.rep ? 2 : 0);
  for (const nivel of [0]) {
    const cand = doGrupo.filter((c) => prefer(c) === nivel && !removidos.has(c.nome));
    if (excesso <= 0 || !cand.length) continue;
    const k = Math.min(excesso, cand.length);
    for (let j = 0; j < k; j++) removidos.add(cand[Math.floor((j * cand.length) / k)].nome);
    excesso -= k;
  }
}
for (let j = casos.length - 1; j >= 0; j--) if (removidos.has(casos[j].nome)) casos.splice(j, 1);
casos.forEach((c, j) => { c.nome = c.nome.replace(/^c\d+/, 'c' + String(j + 1).padStart(3, '0')); });

// ---------- repetições (mesma entrada duas vezes, para detectar não determinismo) ----------
const reps = casos.filter((c) => c.rep);
for (const c of reps) casos.push({ ...c, nome: c.nome + '__rep2', repeteDe: c.nome });
// repetir também alguns casos de caminho feliz
for (const c of casos.filter((x) => !x.repeteDe && /^c\d+__(classificacao__2026-000-000001|compragov__ente2-2029|valores__base-333-33)--/.test(x.nome)))
  casos.push({ ...c, nome: c.nome + '__rep2', repeteDe: c.nome, rep: true });

// ---------- lotes ----------
const base = casos.filter((c) => !c.repeteDe);
const grupos = [...new Set(base.map((c) => c.grupo))];
const porGrupo = Object.fromEntries(grupos.map((g) => [g, base.filter((c) => c.grupo === g)]));
const lote1 = new Set();
let i = 0;
while (lote1.size < 50) {
  const g = grupos[i % grupos.length];
  const pool = porGrupo[g];
  const step = Math.floor(i / grupos.length);
  const c = pool[Math.min(pool.length - 1, step * Math.max(1, Math.floor(pool.length / 4)))];
  if (!lote1.has(c.nome)) lote1.add(c.nome);
  else { const livre = pool.find((x) => !lote1.has(x.nome)); if (livre) lote1.add(livre.nome); }
  i++;
  if (i > 2000) break;
}
const resto = casos.filter((c) => !lote1.has(c.nome) && !c.repeteDe);
const loteDe = new Map();
for (const nme of lote1) loteDe.set(nme, 1);
resto.forEach((c, k) => loteDe.set(c.nome, 2 + Math.floor(k / 100)));
for (const c of casos) c.lote = c.repeteDe ? (loteDe.get(c.repeteDe) === 1 ? 2 : loteDe.get(c.repeteDe)) : loteDe.get(c.nome);
// repetições de lote 1 vão para o lote 2 (o original precisa ter sido gravado antes e com pausa)
fs.writeFileSync(out, JSON.stringify(casos, null, 1));
const cont = {};
for (const c of casos) cont[c.grupo] = (cont[c.grupo] || 0) + 1;
console.log('total', casos.length, JSON.stringify(cont));
const lt = {};
for (const c of casos) lt[c.lote] = (lt[c.lote] || 0) + 1;
console.log('lotes', JSON.stringify(lt));
