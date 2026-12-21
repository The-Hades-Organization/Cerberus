use cerberus_core::modelo::{Cabeca, Dict, Modo};
use cerberus_core::registro::Guarda;
use hades_ui::Tone;
use serde_json::{Value, json};

use super::*;

fn dict(v: Value) -> Dict {
    v.as_object().cloned().unwrap()
}

fn guarda(cab: Cabeca, id: &str, json: Value) -> Guarda {
    let mut g = dict(json);
    g.insert("cabeca".to_owned(), json!(cab.as_str()));
    g.insert("id".to_owned(), json!(id));
    Guarda::try_from(g).unwrap()
}

/// 2026-11-21T12:00:00Z.
const AGORA: f64 = 1_795_262_400.0;

fn v(ts: &str, cabeca: &str, guarda: &str, momento: &str, efeito: &str) -> Dict {
    dict(json!({
        "ts": ts,
        "avaliacao": format!("a-{ts}"),
        "cabeca": cabeca,
        "guarda": guarda,
        "momento": momento,
        "resultado": efeito,
        "efeito": efeito,
        "modo": "barra",
        "evidencia": [{"conferido": "TOKEN=abc", "onde": "src/a.rs:4"}],
    }))
}

#[test]
fn duracao_e_ha_como_o_painel() {
    assert_eq!(duracao(5.4), "5 s");
    assert_eq!(duracao(150.0), "3 min");
    assert_eq!(duracao(3600.0), "1 h");
    assert_eq!(duracao(4500.0), "1,3 h");
    assert_eq!(duracao(36000.0), "10 h");
    assert_eq!(duracao(3.0 * 86400.0), "3 d");
    assert_eq!(ha("2026-11-21T11:59:30Z", AGORA), "agora");
    assert_eq!(ha("2026-11-21T10:00:00Z", AGORA), "há 2 h");
    assert_eq!(ha("x", AGORA), "");
}

#[test]
fn cartao_da_cabeca_conta_regras_tracos_e_ultimo() {
    let guardas = vec![
        guarda(
            Cabeca::Porta,
            "p1",
            json!({"tipo": "exec", "momentos": ["push"], "cmd": ["a.sh"]}),
        ),
        guarda(
            Cabeca::Porta,
            "p2",
            json!({"tipo": "regra", "momentos": ["push"]}),
        ),
        guarda(
            Cabeca::Limiar,
            "l1",
            json!({"tipo": "regra", "momentos": ["plugin"]}),
        ),
    ];
    let mut hist: Vec<Dict> = (0..50)
        .map(|_| v("2026-11-21T09:00:00Z", "porta", "p1", "push", "ok"))
        .collect();
    hist.push(v("2026-11-21T10:00:00Z", "porta", "p1", "push", "barra"));
    hist.push(v("2026-11-21T10:00:00Z", "limiar", "l1", "plugin", "aviso"));
    let c = cartao_cabeca(Cabeca::Porta, &guardas, &hist, Some(Modo::Avisa), AGORA);
    assert_eq!(c.estado, "2 guardas");
    assert_eq!(
        c.estado_resto,
        ["1 só regra escrita", "último veredito há 2 h"]
    );
    assert_eq!(c.tracos.len(), TRACOS);
    assert_eq!(c.tracos.last(), Some(&Tone::Bad));
    assert_eq!((c.barrou, c.avisou), (1, 0));
    assert_eq!(c.legenda.as_deref(), Some("últimos 48 vereditos"));
    assert_eq!(c.modo, "modo avisa · deixa passar e registra");
    let vazio = cartao_cabeca(Cabeca::Vigilia, &guardas, &hist, Some(Modo::Off), AGORA);
    assert_eq!(vazio.estado_resto, ["sem veredito ainda"]);
    assert_eq!(vazio.legenda, None);
    assert_eq!(vazio.modo, "desligada · não avalia");
    assert_eq!(ver_guardas(1, false), "Ver a guarda");
    assert_eq!(ver_guardas(3, false), "Ver as 3 guardas");
    assert_eq!(ver_guardas(3, true), "Esconder as guardas");
}

#[test]
fn porta_conta_hoje_por_momento_e_ordena_o_pior_primeiro() {
    let guardas = vec![
        guarda(
            Cabeca::Porta,
            "ok",
            json!({"titulo": "Passa", "tipo": "exec", "momentos": ["push"], "cmd": ["a"]}),
        ),
        guarda(
            Cabeca::Porta,
            "ruim",
            json!({"titulo": "Barra", "tipo": "exec", "momentos": ["push"], "cmd": ["a"]}),
        ),
        guarda(
            Cabeca::Porta,
            "nova",
            json!({"tipo": "emitida", "momentos": ["release", "tunel"]}),
        ),
    ];
    let hist = vec![
        v("2026-11-20T23:00:00Z", "porta", "ok", "push", "barra"),
        v("2026-11-21T08:00:00Z", "porta", "ok", "push", "ok"),
        v("2026-11-21T09:00:00Z", "porta", "ruim", "push", "barra"),
        v(
            "2026-11-21T09:30:00Z",
            "porta",
            "ruim",
            "comentario",
            "aviso",
        ),
        v("2026-11-21T09:00:00Z", "limiar", "ok", "push", "barra"),
    ];
    let b = bloco_porta(&guardas, &hist, AGORA);
    assert_eq!(
        b.saidas,
        vec![
            SaidaDoMomento {
                nome: "Push",
                total: 2,
                partes: vec![
                    ("1 barrou".to_owned(), Tone::Bad),
                    ("1 passou".to_owned(), Tone::Neutral)
                ],
            },
            SaidaDoMomento {
                nome: "Comentário",
                total: 1,
                partes: vec![("1 avisou".to_owned(), Tone::Warn)],
            },
        ]
    );
    assert_eq!(
        b.calados.as_deref(),
        Some("Nada hoje (UTC) em release, consolidação, artefato ou túnel.")
    );
    let ordem: Vec<_> = b
        .linhas
        .iter()
        .map(|l| (l.titulo.as_str(), l.efeito))
        .collect();
    assert_eq!(
        ordem,
        [
            ("Barra", "aviso"),
            ("Passa", "passa"),
            ("nova", "sem veredito")
        ]
    );
    assert_eq!(b.linhas[0].sub, "TOKEN=●●●●●●●●");
    assert_eq!(b.linhas[2].sub, "release · tunel");
    let nada = bloco_porta(&guardas, &[], AGORA);
    assert!(nada.saidas.is_empty());
    assert_eq!(nada.calados.as_deref(), Some("Nada saiu hoje (UTC)."));
}

fn plugin(ts: &str, aval: &str, nome: &str, guarda: &str, efeito: &str) -> Dict {
    let mut r = v(ts, "limiar", guarda, "plugin", efeito);
    r.insert("avaliacao".to_owned(), json!(aval));
    r.insert(
        "ctx".to_owned(),
        json!({"plugin": nome, "op": "instalar", "commit": "0123456789abcdef"}),
    );
    r
}

#[test]
fn limiar_mostra_a_avaliacao_mais_recente_de_cada_plugin() {
    let guardas = vec![guarda(
        Cabeca::Limiar,
        "l1",
        json!({"tipo": "regra", "momentos": ["plugin"]}),
    )];
    let hist = vec![
        plugin("2026-11-21T08:00:00Z", "a1", "foo", "g1", "barra"),
        plugin("2026-11-21T10:00:00Z", "a2", "foo", "g1", "ok"),
        plugin("2026-11-21T10:00:00Z", "a2", "foo", "g2", "barra"),
        plugin("2026-11-21T09:00:00Z", "a3", "bar", "g1", "ok"),
        v("2026-11-21T11:00:00Z", "limiar", "g1", "push", "barra"),
    ];
    let b = bloco_limiar(&guardas, &hist, AGORA);
    assert_eq!(b.resumo, "2 plugins avaliados · 1 barrado");
    let foo = &b.plugins[0];
    assert_eq!(foo.nome, "foo");
    assert_eq!(foo.op, "instalar");
    assert_eq!(foo.commit.as_deref(), Some("0123456789ab"));
    assert_eq!(foo.quando, "há 2 h");
    let gs: Vec<_> = foo
        .vereditos
        .iter()
        .map(|v| (v.guarda.as_str(), v.efeito))
        .collect();
    assert_eq!(gs, [("g2", "barrado"), ("g1", "passa")]);
    assert_eq!(foo.vereditos[0].evidencia, ["TOKEN=●●●●●●●● em src/a.rs:4"]);
    assert_eq!(b.plugins[1].nome, "bar");
    let vazio = bloco_limiar(&guardas, &[], AGORA);
    assert_eq!(vazio.resumo, "1 guarda no momento plugin");
}

#[test]
fn vigilia_calibra_as_guardas_exec() {
    let guardas = vec![
        guarda(
            Cabeca::Vigilia,
            "b",
            json!({"titulo": "B", "tipo": "exec", "momentos": ["done"], "cmd": ["x"]}),
        ),
        guarda(
            Cabeca::Vigilia,
            "a",
            json!({"titulo": "A", "tipo": "exec", "momentos": ["done"], "cmd": ["x"]}),
        ),
        guarda(
            Cabeca::Vigilia,
            "r",
            json!({"tipo": "regra", "momentos": ["done"]}),
        ),
    ];
    let mut problema = v("2026-11-21T10:00:00Z", "vigilia", "a", "done", "barra");
    problema.insert("efeito".to_owned(), json!("aviso"));
    problema.insert(
        "evidencia".to_owned(),
        json!([{"conferido": "sem teste", "onde": "a.rs"}, {"conferido": "[linha 3] falta", "onde": "b.rs:3"}]),
    );
    problema.insert("ctx".to_owned(), json!({"agente": "ag-1"}));
    let mut invalido = v("2026-11-21T09:00:00Z", "vigilia", "b", "done", "ok");
    invalido.insert("invalido".to_owned(), json!(true));
    let hist = vec![
        v("2026-11-21T08:00:00Z", "vigilia", "a", "done", "ok"),
        problema,
        invalido,
        v("2026-11-21T09:30:00Z", "vigilia", "b", "done", "aviso"),
    ];
    let b = bloco_vigilia(&guardas, &hist, Some(Modo::Avisa), AGORA);
    assert_eq!(b.colunas, ["Passaria", "Avisaria", "Barraria"]);
    assert_eq!(
        b.descricao,
        "Em calibração: 1 de 4 vereditos barrariam no modo barra."
    );
    assert_eq!(b.linhas.len(), 2);
    let a = &b.linhas[0];
    assert_eq!((a.id.as_str(), a.ok, a.aviso, a.barra), ("a", 1, 0, 1));
    let p = a.problema.as_ref().unwrap();
    assert_eq!(p.resumo, "[linha 3] falta");
    assert_eq!(p.onde.as_deref(), Some("b.rs:3"));
    assert_eq!(p.quando, "há 2 h · ag-1");
    assert_eq!(p.evidencia.len(), 2);
    let bl = &b.linhas[1];
    assert_eq!(bl.invalidos_texto().as_deref(), Some("1 inválido"));
    assert_eq!(bl.problema.as_ref().unwrap().resumo, "TOKEN=●●●●●●●●");
    let barra = bloco_vigilia(&guardas, &hist, Some(Modo::Barra), AGORA);
    assert_eq!(barra.colunas, ["Passou", "Avisou", "Barrou"]);
    assert_eq!(barra.descricao, "Modo barra: 1 barras em 4 vereditos.");
}

#[test]
fn barrados_por_guarda_da_que_mais_barrou() {
    let hist = vec![
        v("2026-11-21T08:00:00Z", "porta", "x", "push", "barra"),
        v("2026-11-21T08:30:00Z", "limiar", "y", "plugin", "barra"),
        v("2026-11-21T09:00:00Z", "limiar", "y", "push", "barra"),
        v("2026-11-21T09:30:00Z", "porta", "z", "push", "ok"),
    ];
    let b = barrados(&hist, AGORA);
    let resumo: Vec<_> = b.iter().map(|b| (b.guarda.as_str(), b.vezes)).collect();
    assert_eq!(resumo, [("limiar/y", 2), ("porta/x", 1)]);
    assert_eq!(b[0].ultimo, "último há 3 h em push");
    assert_eq!(resumo_dos_barrados(&b), "3 vezes no histórico");
    assert_eq!(resumo_dos_barrados(&[]), "nada barrado");
}
