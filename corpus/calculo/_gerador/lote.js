#!/usr/bin/env node
// Ferramentas do corpus/calculo.
//   node lote.js montar  <casos.json> <lote> <saida.js>        script Node 22 para rodar dentro do container (POST um a um)
//   node lote.js gravar  <casos.json> <lote> <saida.jsonl> <dir corpus/calculo>   grava as pastas de caso
//   node lote.js pares   <dir corpus/calculo>                  compara repetições e marca não determinismo
//   node lote.js indice  <dir corpus/calculo>                  gera INDEX.md
const fs = require('fs');
const path = require('path');
const [, , modo, ...args] = process.argv;

const corpoBuf = (c) => Buffer.from(c.corpo, c.nome.includes('utf8-invalido') ? 'latin1' : 'utf8');

if (modo === 'montar') {
  const [casosF, lote, out] = args;
  const casos = JSON.parse(fs.readFileSync(casosF, 'utf8')).filter((c) => String(c.lote) === String(lote));
  const cases = casos.map((c) => ({ n: c.nome, path: c.rota, ct: c.ct, b64: corpoBuf(c).toString('base64') }));
  const runner = `
const http = require('http');
const base = new URL(process.env.RTC_REGULAR_URL);
const KEEP = ['content-type', 'x-calc-db-version', 'x-calc-app-version', 'x-warning-dados-simulados', 'cache-control', 'allow', 'www-authenticate'];
function post(c) {
  return new Promise((res) => {
    const buf = Buffer.from(c.b64, 'base64');
    const h = { 'content-length': buf.length };
    if (c.ct) h['content-type'] = c.ct;
    const t0 = Date.now();
    const rq = http.request({ host: base.hostname, port: base.port, path: c.path, method: 'POST', headers: h, timeout: 60000, agent: false }, (r) => {
      const ch = [];
      r.on('data', (d) => ch.push(d));
      r.on('end', () => {
        const hd = {};
        for (const k of KEEP) if (r.headers[k] !== undefined) hd[k] = r.headers[k];
        res({ n: c.n, status: r.statusCode, headers: hd, b64: Buffer.concat(ch).toString('base64'), ms: Date.now() - t0 });
      });
    });
    rq.on('error', (e) => res({ n: c.n, erro: String(e) }));
    rq.on('timeout', () => rq.destroy(new Error('timeout')));
    rq.end(buf);
  });
}
(async () => {
  let falhas = 0;
  for (const c of CASES) {
    const r = await post(c);
    console.log(JSON.stringify(r));
    if (r.erro) { if (++falhas >= 3) { console.error('erro de rede persistente'); process.exit(2); } } else falhas = 0;
    if (r.status === 401 || r.status === 403) { console.error('autenticação exigida'); process.exit(3); }
    await new Promise((x) => setTimeout(x, 150));
  }
})();
`;
  fs.writeFileSync(out, `const CASES = ${JSON.stringify(cases)};\n${runner}`);
  console.log('casos no lote', cases.length);
}

const HDRS = ['content-type', 'x-calc-db-version', 'x-calc-app-version', 'x-warning-dados-simulados', 'cache-control'];

if (modo === 'gravar') {
  const [casosF, lote, jsonl, dir] = args;
  const casos = Object.fromEntries(JSON.parse(fs.readFileSync(casosF, 'utf8')).map((c) => [c.nome, c]));
  const linhas = fs.readFileSync(jsonl, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l));
  let ok = 0;
  for (const r of linhas) {
    const c = casos[r.n];
    if (!c) throw new Error('caso desconhecido ' + r.n);
    if (r.erro) { console.log('ERRO DE REDE', r.n, r.erro); continue; }
    const d = path.join(dir, c.nome);
    fs.mkdirSync(d, { recursive: true });
    fs.writeFileSync(path.join(d, 'request.json'), corpoBuf(c));
    fs.writeFileSync(path.join(d, 'rota.txt'), c.rota);
    const body = Buffer.from(r.b64, 'base64');
    fs.writeFileSync(path.join(d, 'response.json'), body);
    const headers = {};
    for (const h of HDRS) headers[h] = r.headers[h] === undefined ? null : r.headers[h];
    const meta = { status: r.status, headers, grupo: c.grupo, ramo: c.ramo, lote: c.lote };
    if (c.ct !== 'application/json') meta.content_type_requisicao = c.ct;
    if (c.repeteDe) meta.repete_de = c.repeteDe;
    if (r.headers['allow']) meta.allow = r.headers['allow'];
    if (/"timestamp":"/.test(body.toString('utf8'))) meta.variavel = ['timestamp'];
    fs.writeFileSync(path.join(d, 'meta.json'), JSON.stringify(meta, null, 2) + '\n');
    ok++;
  }
  console.log('gravados', ok, 'de', linhas.length);
}

const norm = (t) => t.replace(/"timestamp":"[^"]*"/g, '"timestamp":"T"');
const conj = (t) => {
  try {
    const j = JSON.parse(norm(t));
    const ord = (x) => {
      if (Array.isArray(x)) return x.map(ord).sort((a, b) => (JSON.stringify(a) < JSON.stringify(b) ? -1 : 1));
      if (x && typeof x === 'object') {
        const o = {};
        for (const k of Object.keys(x)) {
          if (k === 'detail' && typeof x[k] === 'string' && x[k].startsWith('Um ou mais campos são inválidos - '))
            o[k] = x[k].replace('Um ou mais campos são inválidos - ', '').split(/(?<=\]) (?=\[)/).map((z) => z.trim()).sort().join(' ');
          else o[k] = ord(x[k]);
        }
        return o;
      }
      return x;
    };
    return JSON.stringify(ord(j));
  } catch (e) { return norm(t); }
};

if (modo === 'pares') {
  const [dir] = args;
  const dirs = fs.readdirSync(dir).filter((n) => fs.existsSync(path.join(dir, n, 'meta.json')));
  const lerM = (n) => JSON.parse(fs.readFileSync(path.join(dir, n, 'meta.json'), 'utf8'));
  const gravaM = (n, m) => fs.writeFileSync(path.join(dir, n, 'meta.json'), JSON.stringify(m, null, 2) + '\n');
  let pares = 0, variou = 0;
  for (const n of dirs) {
    const m = lerM(n);
    if (!m.repete_de) continue;
    const o = m.repete_de;
    if (!fs.existsSync(path.join(dir, o, 'meta.json'))) continue;
    const mo = lerM(o);
    const a = fs.readFileSync(path.join(dir, o, 'response.json'), 'utf8');
    const b = fs.readFileSync(path.join(dir, n, 'response.json'), 'utf8');
    pares++;
    const variacao = [];
    if (mo.status !== m.status) variacao.push('status');
    if (a.includes('"timestamp"')) variacao.push('timestamp');
    const exato = norm(a) === norm(b);
    if (!exato) {
      if (conj(a) === conj(b)) variacao.push('ordem das violações em detail (mesmo conjunto)');
      else variacao.push('conteúdo do corpo');
    }
    const real = variacao.filter((v) => v !== 'timestamp');
    for (const [nome, mm] of [[o, mo], [n, m]]) {
      mm.repetido = true;
      mm.nao_deterministico = real.length > 0;
      mm.variacao_entre_repeticoes = variacao;
      gravaM(nome, mm);
    }
    if (real.length) variou++;
  }
  console.log('pares', pares, 'com variação além do timestamp', variou);
}

if (modo === 'indice') {
  const [dir] = args;
  const dirs = fs.readdirSync(dir).filter((n) => fs.existsSync(path.join(dir, n, 'meta.json'))).sort();
  const linhas = [];
  const porStatus = {}, porRota = {}, porRotaStatus = {}, porGrupo = {}, ndet = [];
  for (const n of dirs) {
    const m = JSON.parse(fs.readFileSync(path.join(dir, n, 'meta.json'), 'utf8'));
    const rota = fs.readFileSync(path.join(dir, n, 'rota.txt'), 'utf8');
    const txt = fs.readFileSync(path.join(dir, n, 'response.json'), 'utf8');
    let itens = '', erros = 0, extra = '';
    try {
      const j = JSON.parse(txt);
      if (Array.isArray(j.objetos)) { itens = j.objetos.length; erros = j.objetos.reduce((s, o) => s + (o.erros ? o.erros.length : 0), 0); }
      if (Array.isArray(j.errors)) erros += j.errors.length;
      else if (j.type && j.title) erros += 1;
      if (j.baseCalculo !== undefined) itens = 1;
    } catch (e) { extra = txt.length === 0 ? 'corpo vazio' : 'corpo não JSON'; }
    const st = String(m.status);
    porStatus[st] = (porStatus[st] || 0) + 1;
    porRota[rota] = (porRota[rota] || 0) + 1;
    porRotaStatus[rota] = porRotaStatus[rota] || {};
    porRotaStatus[rota][st] = (porRotaStatus[rota][st] || 0) + 1;
    porGrupo[m.grupo] = (porGrupo[m.grupo] || 0) + 1;
    if (m.nao_deterministico) ndet.push(`${n} (${m.variacao_entre_repeticoes.join('; ')})`);
    const flags = [m.repete_de ? 'repetição' : '', m.nao_deterministico ? 'NÃO DETERMINÍSTICO' : '', extra].filter(Boolean).join(', ');
    linhas.push(`| ${n} | \`${rota}\` | ${m.status} | ${itens} | ${erros} | ${m.grupo} | ${String(m.ramo).replace(/\|/g, '/')}${flags ? ' [' + flags + ']' : ''} |`);
  }
  const ordena = (o) => Object.entries(o).sort((a, b) => a[0].localeCompare(b[0]));
  let md = `# Corpus de paridade: cálculo do regime regular (ampliação)\n\n`;
  md += `Gerado por POST real contra o serviço Java em produção (\`deploy-nfse-prod-a-1\`, rede interna), uma chamada por vez, com pausa. Só POST de cálculo, sem efeitos colaterais.\n`;
  md += `Rotas com o context-path \`/api\`. \`request.json\` é o corpo byte a byte (mesmo para JSON inválido); \`response.json\` é o corpo exato da resposta (pode estar vazio); \`meta.json\` traz status, cabeçalhos (content-type, x-calc-*, x-warning-dados-simulados, cache-control), o grupo e o **ramo ou regra** que o caso mira.\n`;
  md += `Casos com \`repete_de\` repetem a mesma entrada de outro caso, para detectar não determinismo; \`meta.json\` registra \`nao_deterministico\` e \`variacao_entre_repeticoes\`. O \`timestamp\` dos ProblemDetail sempre varia (\`variavel: ["timestamp"]\`).\n`;
  md += `\`itens\` = tamanho de \`objetos\`; \`erros\` = soma dos \`erros\` por item mais \`errors\` do corpo, ou 1 para ProblemDetail sem lista; na NFS-e \`itens\` = 1 quando há \`baseCalculo\`.\n\n`;
  md += `Total: **${dirs.length}** casos.\n\n## Distribuição\n\n### Por rota\n\n| rota | casos |\n|---|---|\n` + ordena(porRota).map(([k, v]) => `| \`${k}\` | ${v} |`).join('\n') + '\n\n';
  md += `### Por status HTTP\n\n| status | casos |\n|---|---|\n` + ordena(porStatus).map(([k, v]) => `| ${k} | ${v} |`).join('\n') + '\n\n';
  md += `### Rota x status\n\n| rota | status | casos |\n|---|---|---|\n` + ordena(porRotaStatus).flatMap(([r, o]) => ordena(o).map(([s, v]) => `| \`${r}\` | ${s} | ${v} |`)).join('\n') + '\n\n';
  md += `### Por grupo\n\n| grupo | casos |\n|---|---|\n` + ordena(porGrupo).map(([k, v]) => `| ${k} | ${v} |`).join('\n') + '\n\n';
  md += `### Não determinismo entre repetições\n\n` + (ndet.length ? ndet.map((x) => `- ${x}`).join('\n') : 'Nenhuma variação além do \`timestamp\` até agora.') + '\n\n';
  md += `## Casos\n\n| nome | rota | status | itens | erros | grupo | ramo ou regra |\n|---|---|---|---|---|---|---|\n` + linhas.join('\n') + '\n';
  fs.writeFileSync(path.join(dir, 'INDEX.md'), md);
  console.log('INDEX.md', dirs.length);
}
