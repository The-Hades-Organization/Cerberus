//! Tela Cabeças: o cartão de cada cabeça, os blocos da Porta, do Limiar e da Vigília e "O que cada guarda barrou",
//! como a página Cerberus do painel web (`kit/panel/ui/pages/cerberus.tsx` e `kit/panel/ui/cerberus/*.tsx`). Tudo
//! puro: o histórico e o registro entram prontos e saem linhas e textos.

use cerberus_core::modelo::{Cabeca, Dict, Modo, Tipo, now_iso};
use cerberus_core::registro::Guarda;
use hades_core::journal::parse_iso;
use hades_ui::Tone;
use serde_json::Value;

use super::{evidencia, mascarar, plural, texto, veredito};

/// `dur` (`kit/panel/ui/app.tsx:94`): segundos em `s`, `min`, `h` (uma casa, vírgula) ou `d`.
pub fn duracao(s: f64) -> String {
    if s < 60.0 {
        format!("{} s", s.round())
    } else if s < 3600.0 {
        format!("{} min", (s / 60.0).round())
    } else if s < 86400.0 {
        // `toFixed(1)` arredonda o empate para cima; o `{:.1}` do Rust, para o par
        let h = (s / 3600.0 * 10.0).round() / 10.0;
        format!("{h:.1}").replacen(".0", "", 1).replace('.', ",") + " h"
    } else {
        format!("{} d", (s / 86400.0).round())
    }
}

/// `ago` (`kit/panel/ui/app.tsx:1223`): "agora" abaixo de 45 s, senão "há <duração>". Data ilegível volta vazia.
pub fn ha(ts: &str, agora_s: f64) -> String {
    let Some(ms) = parse_iso(ts) else {
        return String::new();
    };
    let s = agora_s - ms as f64 / 1000.0;
    if s < 45.0 {
        "agora".to_owned()
    } else {
        format!("há {}", duracao(s))
    }
}

/// O pior primeiro (`ORDEM` dos blocos): o que barrou é o que o dono precisa ver; sem veredito por último.
fn ordem_do_efeito(efeito: &str) -> u8 {
    match efeito {
        "barra" => 0,
        "liberado" => 1,
        "aviso" => 2,
        "ok" => 3,
        _ => 9,
    }
}

fn da_cabeca(historico: &[Dict], cab: Cabeca) -> Vec<&Dict> {
    historico
        .iter()
        .filter(|r| texto(r, "cabeca") == cab.as_str())
        .collect()
}

fn ctx<'a>(r: &'a Dict, chave: &str) -> Option<&'a str> {
    r.get("ctx")
        .and_then(Value::as_object)
        .and_then(|c| c.get(chave))
        .and_then(Value::as_str)
        .filter(|v| !v.is_empty())
}

/// Uma linha de evidência como a página escreve: `conferido em onde`, mascarada.
fn frases_da_evidencia(r: &Dict) -> Vec<String> {
    evidencia(r)
        .into_iter()
        .map(|e| match (e.conferido.is_empty(), e.onde.is_empty()) {
            (_, true) => e.conferido,
            (true, false) => e.onde,
            _ => format!("{} em {}", e.conferido, e.onde),
        })
        .collect()
}

fn detalhe(r: &Dict) -> Option<String> {
    Some(texto(r, "detalhe"))
        .filter(|d| !d.is_empty())
        .map(mascarar)
}

/// Rótulo e tom de um efeito, ou "sem veredito" quando a guarda ainda não deu nenhum.
pub fn efeito_ou_nada(efeito: Option<&str>) -> (&'static str, Tone) {
    match efeito {
        Some(e) => veredito(e),
        None => ("sem veredito", Tone::Neutral),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Cartão da cabeça (`HeadCard`, `pages/cerberus.tsx:340-377`)

/// Vereditos recentes desenhados no cartão (`CB_TRACOS`).
pub const TRACOS: usize = 48;

/// O que cada cabeça cuida (`CB_ASPECT`).
pub fn aspecto(cab: Cabeca) -> &'static str {
    match cab {
        Cabeca::Porta => "O que sai: push, comentário de PR, artefato, túnel e release",
        Cabeca::Limiar => "O que entra: plugin, hooks, páginas e rotas do painel",
        _ => "O que acontece dentro: DONE e coerência entre plano, registro e realidade",
    }
}

/// O modo no cartão (`CB_MODE`): tom do ponto e texto, com o que o modo faz à vista.
pub fn modo_do_cartao(modo: Option<Modo>) -> (Tone, String) {
    match modo {
        Some(Modo::Barra) => (Tone::Info, "modo barra · bloqueia".to_owned()),
        Some(Modo::Avisa) => (
            Tone::Warn,
            "modo avisa · deixa passar e registra".to_owned(),
        ),
        Some(_) => (Tone::Neutral, "desligada · não avalia".to_owned()),
        None => (Tone::Neutral, "modo —".to_owned()),
    }
}

/// Tom do traço de um efeito (`CB_TRACO`): liberado e desconhecido ficam neutros.
pub fn tom_do_traco(efeito: &str) -> Tone {
    match efeito {
        "ok" => Tone::Ok,
        "aviso" => Tone::Warn,
        "barra" => Tone::Bad,
        _ => Tone::Neutral,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CartaoCabeca {
    pub cabeca: Cabeca,
    pub aspecto: &'static str,
    pub modo_tom: Tone,
    pub modo: String,
    /// Linha de estado: o número de guardas e os vizinhos apagados.
    pub estado: String,
    pub estado_resto: Vec<String>,
    pub tracos: Vec<Tone>,
    /// "últimos N vereditos" e, se houver, quantos barraram e avisaram.
    pub legenda: Option<String>,
    pub barrou: usize,
    pub avisou: usize,
    pub guardas: Vec<super::LinhaGuarda>,
}

pub fn cartao_cabeca(
    cab: Cabeca,
    guardas: &[Guarda],
    historico: &[Dict],
    modo: Option<Modo>,
    agora_s: f64,
) -> CartaoCabeca {
    let linhas = super::guardas_da_cabeca(guardas, cab);
    let regras = guardas
        .iter()
        .filter(|g| g.cabeca == cab && g.tipo == Tipo::Regra)
        .count();
    let hist = da_cabeca(historico, cab);
    let recentes = &hist[hist.len().saturating_sub(TRACOS)..];
    let conta = |ef: &str| recentes.iter().filter(|r| texto(r, "efeito") == ef).count();
    let (barrou, avisou) = (conta("barra"), conta("aviso"));
    let mut resto = Vec::new();
    if regras > 0 {
        resto.push(format!("{regras} só regra escrita"));
    }
    resto.push(match hist.last() {
        Some(r) => format!("último veredito {}", ha(texto(r, "ts"), agora_s)),
        None => "sem veredito ainda".to_owned(),
    });
    let (modo_tom, modo) = modo_do_cartao(modo);
    CartaoCabeca {
        cabeca: cab,
        aspecto: aspecto(cab),
        modo_tom,
        modo,
        estado: plural(linhas.len(), "guarda", "guardas"),
        estado_resto: resto,
        tracos: recentes
            .iter()
            .map(|r| tom_do_traco(texto(r, "efeito")))
            .collect(),
        legenda: (!recentes.is_empty()).then(|| format!("últimos {} vereditos", recentes.len())),
        barrou,
        avisou,
        guardas: linhas,
    }
}

/// Texto do botão que abre a lista de guardas do cartão.
pub fn ver_guardas(n: usize, aberta: bool) -> String {
    match (aberta, n) {
        (true, _) => "Esconder as guardas".to_owned(),
        (false, 1) => "Ver a guarda".to_owned(),
        (false, n) => format!("Ver as {}", plural(n, "guarda", "guardas")),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Porta: o que saiu hoje (`kit/panel/ui/cerberus/porta.tsx`)

const MOMENTOS_DA_PORTA: [(&str, &str); 6] = [
    ("push", "Push"),
    ("release", "Release"),
    ("consolidacao", "Consolidação"),
    ("comentario", "Comentário"),
    ("artefato", "Artefato"),
    ("tunel", "Túnel"),
];

/// Partes da contagem de um momento (`PARTES`): efeito, verbo e tom, do pior para o melhor.
const PARTES: [(&str, &str, Tone); 4] = [
    ("barra", "barrou", Tone::Bad),
    ("aviso", "avisou", Tone::Warn),
    ("liberado", "liberado", Tone::Info),
    ("ok", "passou", Tone::Neutral),
];

/// Um momento que teve saída hoje (UTC).
#[derive(Clone, Debug, PartialEq)]
pub struct SaidaDoMomento {
    pub nome: &'static str,
    pub total: usize,
    /// Só as partes com contagem: `("2 barrou", Bad)`.
    pub partes: Vec<(String, Tone)>,
}

/// A guarda da Porta com o último veredito dela.
#[derive(Clone, Debug, PartialEq)]
pub struct LinhaDaPorta {
    pub efeito: &'static str,
    pub tom: Tone,
    pub titulo: String,
    /// A primeira evidência do último veredito, ou os momentos da guarda.
    pub sub: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BlocoPorta {
    pub saidas: Vec<SaidaDoMomento>,
    /// "Nada hoje (UTC) em …" ou "Nada saiu hoje (UTC)."; `None` quando todo momento teve saída.
    pub calados: Option<String>,
    pub linhas: Vec<LinhaDaPorta>,
}

/// `a, b ou c`.
fn lista_com_ou(itens: &[String]) -> String {
    match itens {
        [] => String::new(),
        [um] => um.clone(),
        [inicio @ .., ultimo] => format!("{} ou {ultimo}", inicio.join(", ")),
    }
}

pub fn bloco_porta(guardas: &[Guarda], historico: &[Dict], agora_s: f64) -> BlocoPorta {
    let hist = da_cabeca(historico, Cabeca::Porta);
    let hoje = now_iso(agora_s)[..10].to_owned();
    let mut saidas = Vec::new();
    let mut calados = Vec::new();
    for (id, nome) in MOMENTOS_DA_PORTA {
        let do_dia: Vec<&&Dict> = hist
            .iter()
            .filter(|r| texto(r, "momento") == id && texto(r, "ts").starts_with(&hoje))
            .collect();
        let conta = |ef: &str| do_dia.iter().filter(|r| texto(r, "efeito") == ef).count();
        let partes: Vec<(String, Tone)> = PARTES
            .iter()
            .map(|(ef, verbo, tom)| (conta(ef), *verbo, *tom))
            .filter(|(n, ..)| *n > 0)
            .map(|(n, verbo, tom)| (format!("{n} {verbo}"), tom))
            .collect();
        let total = PARTES.iter().map(|(ef, ..)| conta(ef)).sum::<usize>();
        if total > 0 {
            saidas.push(SaidaDoMomento {
                nome,
                total,
                partes,
            });
        } else {
            calados.push(nome.to_lowercase());
        }
    }
    let calados = match (calados.is_empty(), saidas.is_empty()) {
        (true, _) => None,
        (false, true) => Some("Nada saiu hoje (UTC).".to_owned()),
        (false, false) => Some(format!("Nada hoje (UTC) em {}.", lista_com_ou(&calados))),
    };
    // o último veredito de cada guarda: o histórico vai do mais velho ao mais novo
    let ultimo = |id: &str| {
        hist.iter()
            .enumerate()
            .filter(|(_, r)| texto(r, "guarda") == id)
            .max_by(|(i, a), (j, b)| texto(a, "ts").cmp(texto(b, "ts")).then(j.cmp(i)))
            .map(|(_, r)| *r)
    };
    let mut linhas: Vec<(u8, LinhaDaPorta)> = guardas
        .iter()
        .filter(|g| g.cabeca == Cabeca::Porta)
        .map(|g| {
            let v = ultimo(&g.id);
            let ef = v.map(|r| texto(r, "efeito"));
            let (efeito, tom) = efeito_ou_nada(ef);
            let sub = v
                .and_then(|r| evidencia(r).into_iter().next())
                .map(|e| e.conferido)
                .filter(|c| !c.is_empty())
                .unwrap_or_else(|| {
                    g.momentos
                        .iter()
                        .map(|m| m.as_str())
                        .collect::<Vec<_>>()
                        .join(" · ")
                });
            let linha = LinhaDaPorta {
                efeito,
                tom,
                titulo: if g.titulo.is_empty() {
                    g.id.clone()
                } else {
                    g.titulo.clone()
                },
                sub,
            };
            (ef.map_or(9, ordem_do_efeito), linha)
        })
        .collect();
    linhas.sort_by_key(|(o, _)| *o);
    BlocoPorta {
        saidas,
        calados,
        linhas: linhas.into_iter().map(|(_, l)| l).collect(),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Limiar: o que tentou entrar (`kit/panel/ui/cerberus/limiar.tsx`)

#[derive(Clone, Debug, PartialEq)]
pub struct VereditoDoPlugin {
    pub efeito: &'static str,
    pub tom: Tone,
    pub guarda: String,
    pub detalhe: Option<String>,
    /// Até três evidências, `conferido em onde`.
    pub evidencia: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PluginAvaliado {
    pub nome: String,
    pub op: String,
    pub commit: Option<String>,
    pub quando: String,
    /// Os vereditos da avaliação mais recente, do pior para o melhor.
    pub vereditos: Vec<VereditoDoPlugin>,
    pub barrou: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BlocoLimiar {
    pub resumo: String,
    pub plugins: Vec<PluginAvaliado>,
}

/// `porPlugin`: a avaliação mais recente de cada plugin, os plugins do mais recente para o mais velho.
pub fn bloco_limiar(guardas: &[Guarda], historico: &[Dict], agora_s: f64) -> BlocoLimiar {
    struct Entrada<'a> {
        nome: String,
        ts: &'a str,
        avaliacao: &'a str,
        op: Option<&'a str>,
        commit: Option<&'a str>,
        vs: Vec<&'a Dict>,
    }
    let mut por_nome: Vec<Entrada> = Vec::new();
    for v in da_cabeca(historico, Cabeca::Limiar) {
        if texto(v, "momento") != "plugin" {
            continue;
        }
        let nome = ctx(v, "plugin").unwrap_or("(sem nome)").to_owned();
        let ts = texto(v, "ts");
        let nova = || Entrada {
            nome: nome.clone(),
            ts,
            avaliacao: texto(v, "avaliacao"),
            op: ctx(v, "op"),
            commit: ctx(v, "commit"),
            vs: Vec::new(),
        };
        // avaliação mais nova do plugin recomeça a lista; empate de `ts` fica com a primeira vista
        let i = match por_nome.iter().position(|e| e.nome == nome) {
            Some(i) if ts > por_nome[i].ts => {
                por_nome[i] = nova();
                i
            }
            Some(i) => i,
            None => {
                por_nome.push(nova());
                por_nome.len() - 1
            }
        };
        let e = &mut por_nome[i];
        if e.avaliacao == texto(v, "avaliacao") {
            e.vs.push(v);
        }
    }
    por_nome.sort_by(|a, b| b.ts.cmp(a.ts));
    let plugins: Vec<PluginAvaliado> = por_nome
        .into_iter()
        .map(|e| {
            let mut vs = e.vs;
            vs.sort_by_key(|v| ordem_do_efeito(texto(v, "efeito")));
            let barrou = vs.iter().any(|v| texto(v, "efeito") == "barra");
            PluginAvaliado {
                nome: e.nome,
                op: e.op.unwrap_or("plugin").to_owned(),
                commit: e.commit.map(|c| c.chars().take(12).collect()),
                quando: ha(e.ts, agora_s),
                vereditos: vs
                    .into_iter()
                    .map(|v| {
                        let (efeito, tom) = veredito(texto(v, "efeito"));
                        VereditoDoPlugin {
                            efeito,
                            tom,
                            guarda: texto(v, "guarda").to_owned(),
                            detalhe: detalhe(v),
                            evidencia: frases_da_evidencia(v).into_iter().take(3).collect(),
                        }
                    })
                    .collect(),
                barrou,
            }
        })
        .collect();
    let resumo = if plugins.is_empty() {
        let n = guardas
            .iter()
            .filter(|g| g.cabeca == Cabeca::Limiar)
            .count();
        format!("{} no momento plugin", plural(n, "guarda", "guardas"))
    } else {
        let barrados = plugins.iter().filter(|p| p.barrou).count();
        let b = if barrados == 0 {
            "nenhum barrado".to_owned()
        } else {
            plural(barrados, "barrado", "barrados")
        };
        format!(
            "{} · {b}",
            plural(plugins.len(), "plugin avaliado", "plugins avaliados")
        )
    };
    BlocoLimiar { resumo, plugins }
}

// ---------------------------------------------------------------------------------------------------------------
// Vigília: calibração das guardas exec (`kit/panel/ui/cerberus/vigilia.tsx`)

/// O último veredito que não foi `ok` de uma guarda.
#[derive(Clone, Debug, PartialEq)]
pub struct Problema {
    /// O detalhe, ou a evidência que aponta a linha (`[...]`), ou a primeira.
    pub resumo: String,
    pub onde: Option<String>,
    /// "há 2 h · agente".
    pub quando: String,
    /// A evidência inteira, para a linha aberta.
    pub evidencia: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LinhaCalibracao {
    pub id: String,
    pub titulo: String,
    pub descricao: Option<String>,
    pub momentos: String,
    pub ok: usize,
    pub aviso: usize,
    pub barra: usize,
    pub invalidos: usize,
    pub problema: Option<Problema>,
}

impl LinhaCalibracao {
    /// "2 inválidos": vereditos descartados (guarda quebrada ou fora do tempo).
    pub fn invalidos_texto(&self) -> Option<String> {
        (self.invalidos > 0).then(|| plural(self.invalidos, "inválido", "inválidos"))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BlocoVigilia {
    /// "Em calibração: X de Y vereditos barrariam no modo barra." em `avisa`.
    pub descricao: String,
    /// Cabeçalhos das três contagens: no condicional fora do modo barra.
    pub colunas: [&'static str; 3],
    pub linhas: Vec<LinhaCalibracao>,
}

fn verdadeiro(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

fn problema(v: &Dict, agora_s: f64) -> Problema {
    let ev = evidencia(v);
    let e = ev
        .iter()
        .find(|x| x.conferido.starts_with('['))
        .or(ev.first());
    let resumo = detalhe(v)
        .or_else(|| e.map(|e| e.conferido.clone()))
        .unwrap_or_default();
    let mut quando = ha(texto(v, "ts"), agora_s);
    if let Some(agente) = ctx(v, "agente") {
        quando = format!("{quando} · {}", mascarar(agente));
    }
    Problema {
        resumo,
        onde: e.map(|e| e.onde.clone()).filter(|o| !o.is_empty()),
        quando,
        evidencia: frases_da_evidencia(v),
    }
}

pub fn bloco_vigilia(
    guardas: &[Guarda],
    historico: &[Dict],
    modo: Option<Modo>,
    agora_s: f64,
) -> BlocoVigilia {
    let execs: Vec<&Guarda> = guardas
        .iter()
        .filter(|g| g.cabeca == Cabeca::Vigilia && g.tipo == Tipo::Exec)
        .collect();
    let mut linhas: Vec<(LinhaCalibracao, Option<&Dict>)> = execs
        .iter()
        .map(|g| {
            (
                LinhaCalibracao {
                    id: g.id.clone(),
                    titulo: g.titulo.clone(),
                    descricao: g
                        .texto("descricao")
                        .filter(|d| !d.is_empty())
                        .map(str::to_owned),
                    momentos: g
                        .momentos
                        .iter()
                        .map(|m| m.as_str())
                        .collect::<Vec<_>>()
                        .join(" · "),
                    ok: 0,
                    aviso: 0,
                    barra: 0,
                    invalidos: 0,
                    problema: None,
                },
                None,
            )
        })
        .collect();
    for v in da_cabeca(historico, Cabeca::Vigilia) {
        let Some((c, prob)) = linhas.iter_mut().find(|(c, _)| c.id == texto(v, "guarda")) else {
            continue;
        };
        match texto(v, "resultado") {
            "ok" => c.ok += 1,
            "aviso" => c.aviso += 1,
            "barra" => c.barra += 1,
            _ => {}
        }
        if verdadeiro(v.get("invalido")) {
            c.invalidos += 1;
        }
        if texto(v, "resultado") != "ok" {
            *prob = Some(v);
        }
    }
    let mut linhas: Vec<LinhaCalibracao> = linhas
        .into_iter()
        .map(|(mut c, prob)| {
            c.problema = prob.map(|v| problema(v, agora_s));
            c
        })
        .collect();
    linhas.sort_by(|a, b| {
        b.barra
            .cmp(&a.barra)
            .then(b.aviso.cmp(&a.aviso))
            .then_with(|| a.id.cmp(&b.id))
    });
    let total: usize = linhas.iter().map(|c| c.ok + c.aviso + c.barra).sum();
    let barrariam: usize = linhas.iter().map(|c| c.barra).sum();
    let colunas = if modo == Some(Modo::Barra) {
        ["Passou", "Avisou", "Barrou"]
    } else {
        ["Passaria", "Avisaria", "Barraria"]
    };
    let descricao = if modo == Some(Modo::Avisa) {
        format!("Em calibração: {barrariam} de {total} vereditos barrariam no modo barra.")
    } else {
        let m = modo.map_or("—", |m| m.as_str());
        format!("Modo {m}: {barrariam} barras em {total} vereditos.")
    };
    BlocoVigilia {
        descricao,
        colunas,
        linhas,
    }
}

// ---------------------------------------------------------------------------------------------------------------
// O que cada guarda barrou (`Barred`, `pages/cerberus.tsx:482-499`; `state`, `src/lib/cerberus.ts:562-575`)

#[derive(Clone, Debug, PartialEq)]
pub struct Barrado {
    /// `cabeca/guarda`.
    pub guarda: String,
    pub vezes: usize,
    /// "último há 2 h em push".
    pub ultimo: String,
    pub evidencia: Vec<String>,
}

/// Barras por guarda no histórico, da que mais barrou para a que menos; empate fica na ordem da primeira barra.
pub fn barrados(historico: &[Dict], agora_s: f64) -> Vec<Barrado> {
    let mut grupos: Vec<(String, usize, &Dict)> = Vec::new();
    for r in historico.iter().filter(|r| texto(r, "efeito") == "barra") {
        let chave = format!("{}/{}", texto(r, "cabeca"), texto(r, "guarda"));
        match grupos.iter_mut().find(|g| g.0 == chave) {
            Some(g) => {
                g.1 += 1;
                g.2 = r;
            }
            None => grupos.push((chave, 1, r)),
        }
    }
    grupos.sort_by_key(|g| std::cmp::Reverse(g.1));
    grupos
        .into_iter()
        .map(|(guarda, vezes, r)| Barrado {
            guarda,
            vezes,
            ultimo: format!(
                "último {} em {}",
                ha(texto(r, "ts"), agora_s),
                texto(r, "momento")
            ),
            evidencia: frases_da_evidencia(r),
        })
        .collect()
}

/// "3 vezes no histórico", ou "nada barrado".
pub fn resumo_dos_barrados(lista: &[Barrado]) -> String {
    if lista.is_empty() {
        return "nada barrado".to_owned();
    }
    let vezes = lista.iter().map(|b| b.vezes).sum();
    format!("{} no histórico", plural(vezes, "vez", "vezes"))
}

#[cfg(test)]
mod tests;
