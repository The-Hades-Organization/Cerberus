use cerberus_core::modelo::{Cabeca, Dict, Modo, now_iso};
use cerberus_core::registro::Guarda;
use hades_ui::Tone;
use serde_json::{Value, json};

use super::*;

fn dict(v: Value) -> Dict {
    v.as_object().cloned().unwrap()
}

fn registro(ts: &str, cabeca: &str, guarda: &str, efeito: &str) -> Dict {
    dict(json!({
        "ts": ts,
        "avaliacao": "a1",
        "cabeca": cabeca,
        "guarda": guarda,
        "momento": "push",
        "resultado": efeito,
        "evidencia": [{"conferido": "API_KEY=abc123", "onde": "src/a.rs:4", "trecho": "API_KEY=abc123"}],
        "detalhe": "achou TOKEN=xyz",
        "modo": "barra",
        "efeito": efeito,
    }))
}

#[test]
fn tarefa_descarta_geracao_velha() {
    let mut t = Tarefa::default();
    let g = t.iniciar().unwrap();
    assert!(t.carregando());
    assert_eq!(t.iniciar(), None);
    t.invalidar();
    assert!(!t.carregando());
    let g2 = t.iniciar().unwrap();
    assert!(!t.concluir(g));
    assert!(t.carregando());
    assert!(t.concluir(g2));
    assert!(!t.carregando());
}

#[test]
fn telas_na_ordem_do_trilho() {
    assert_eq!(tela_da_tecla("1", false), Some(Tela::Vereditos));
    assert_eq!(tela_da_tecla("2", false), Some(Tela::Cabecas));
    assert_eq!(tela_da_tecla("7", false), Some(Tela::Configuracoes));
    assert_eq!(tela_da_tecla("0", false), None);
    assert_eq!(tela_da_tecla("8", false), None);
    assert_eq!(tela_da_tecla("a", false), None);
    for t in Tela::TODAS {
        assert_eq!(Tela::de_rotulo(t.rotulo()), Some(t));
    }
    assert_eq!(Tela::de_nome("modos"), Some(Tela::Modos));
    assert_eq!(Tela::de_nome("x"), None);
}

#[test]
fn atalho_de_tela_nao_vale_com_campo_focado() {
    assert_eq!(tela_da_tecla("1", true), None);
    assert_eq!(tela_da_tecla("3", true), None);
}

#[test]
fn filtro_olha_a_cabeca_e_o_efeito() {
    let barra = registro("t", "porta", "g", "barra");
    let aviso = registro("t", "limiar", "g", "aviso");
    let barrados = Filtro::TODOS.com_efeito(Some("barra"));
    assert!(barrados.aceita(&barra) && !barrados.aceita(&aviso));
    let limiar = Filtro::TODOS.com_indice_da_cabeca(2);
    assert_eq!(limiar.cabeca, Some(Cabeca::Limiar));
    assert!(limiar.aceita(&aviso) && !limiar.aceita(&barra));
    assert!(!limiar.com_efeito(Some("barra")).aceita(&aviso));
    assert!(Filtro::TODOS.aceita(&barra) && !Filtro::TODOS.ativo());
    assert_eq!(
        Filtro::TODOS.com_indice_do_efeito(4).efeito,
        Some("liberado")
    );
    assert_eq!(Filtro::TODOS.com_indice_do_efeito(9), Filtro::TODOS);
    assert_eq!(barrados.indice_do_efeito(), 3);
    assert_eq!(limiar.indice_da_cabeca(), 2);
    assert_eq!(Filtro::TODOS.indice_da_cabeca(), 0);
}

#[test]
fn opcoes_do_filtro_com_contagem() {
    let hist = vec![
        registro("1", "porta", "a", "barra"),
        registro("2", "porta", "b", "ok"),
        registro("3", "vigilia", "c", "barra"),
    ];
    assert_eq!(
        opcoes_de_cabeca(&hist),
        ["Todas", "Porta 2", "Limiar 0", "Vigília 1"]
    );
    assert_eq!(
        opcoes_de_efeito(&hist),
        ["Todos", "Passa 1", "Aviso 0", "Barrado 2", "Liberado 0"]
    );
    assert_eq!(vazio_do_historico(&[]), "Nenhum veredito ainda");
    assert_eq!(vazio_do_historico(&hist), "Nenhum veredito com este filtro");
}

#[test]
fn historico_em_paginas_de_50() {
    assert_eq!(mostrar_mais(30, PAGINA), None);
    assert_eq!(mostrar_mais(50, PAGINA), None);
    assert_eq!(
        mostrar_mais(70, PAGINA).as_deref(),
        Some("Mostrar mais 20 de 20")
    );
    assert_eq!(
        mostrar_mais(170, PAGINA).as_deref(),
        Some("Mostrar mais 50 de 120")
    );
}

#[test]
fn veredito_mudado_pelo_modo_diz_o_que_a_guarda_disse() {
    let mut r = registro("t", "porta", "g", "liberado");
    r.insert("resultado".to_owned(), json!("barra"));
    assert_eq!(rotulo_com_resultado(&r), "liberado (disse barra)");
    assert_eq!(linha_veredito(&r).tom, Tone::Info);
    assert_eq!(
        rotulo_com_resultado(&registro("t", "porta", "g", "ok")),
        "passa"
    );
}

#[test]
fn tons_do_veredito() {
    assert_eq!(veredito("barra"), ("barrado", Tone::Bad));
    assert_eq!(veredito("aviso"), ("aviso", Tone::Warn));
    assert_eq!(veredito("ok"), ("passa", Tone::Ok));
    assert_eq!(veredito("liberado"), ("liberado", Tone::Info));
    assert_eq!(veredito("?"), ("—", Tone::Neutral));
}

#[test]
fn hora_e_data() {
    assert_eq!(hora("2026-11-21T13:02:44.000Z"), "13:02");
    assert_eq!(data_hora("2026-11-21T13:02:44.000Z"), "2026-11-21 13:02:44");
    assert_eq!(hora("ontem"), "ontem");
}

#[test]
fn mascara_valor_e_token_mas_deixa_o_caminho() {
    assert_eq!(mascarar("API_KEY=abc123"), "API_KEY=●●●●●●●●");
    assert_eq!(
        mascarar("token ghp1234567890abcdefXYZ em uso"),
        "token ●●●●●●●● em uso"
    );
    assert_eq!(mascarar("src/lib/a/b.rs:4"), "src/lib/a/b.rs:4");
    assert_eq!(mascarar("x= =y"), "x= =y");
}

#[test]
fn evidencia_nunca_traz_o_trecho() {
    let r = registro("t", "porta", "g", "barra");
    assert_eq!(
        evidencia(&r),
        vec![ItemEvidencia {
            onde: "src/a.rs:4".to_owned(),
            conferido: "API_KEY=●●●●●●●●".to_owned(),
        }]
    );
    let linha = linha_veredito(&r);
    assert_eq!(linha.evidencia, "src/a.rs:4");
    assert_eq!(linha.cabeca, "Porta");
    assert_eq!(linha.tom, Tone::Bad);
    assert_eq!(linha.celulas().len(), COLUNAS_VEREDITOS.len());
}

#[test]
fn so_a_coluna_veredito_tem_cor() {
    assert_eq!(COLUNAS_VEREDITOS[COLUNA_DO_VEREDITO], "Veredito");
    for (efeito, rotulo, tom) in [
        ("barra", "barrado", Tone::Bad),
        ("aviso", "aviso", Tone::Warn),
        ("ok", "passa", Tone::Ok),
    ] {
        let linha = linha_veredito(&registro("t", "porta", "g", efeito));
        assert_eq!(linha.celulas()[COLUNA_DO_VEREDITO], rotulo);
        let tons = linha.tons();
        assert_eq!(tons[COLUNA_DO_VEREDITO], Some(tom));
        assert_eq!(tons.iter().flatten().count(), 1);
    }
}

#[test]
fn inspecao_mascara_detalhe_e_mostra_excecao() {
    let mut r = registro("2026-11-21T13:02:44.000Z", "limiar", "segredos", "liberado");
    r.insert("excecao".to_owned(), json!({"id": "x-1"}));
    let i = inspecao(&r);
    assert_eq!(i.titulo, "segredos");
    assert_eq!(i.tom, Tone::Info);
    assert_eq!(i.detalhe.as_deref(), Some("achou TOKEN=●●●●●●●●"));
    assert!(i.meta.contains(&("Exceção", "x-1".to_owned())));
    assert!(i.meta.contains(&("Cabeça", "Limiar".to_owned())));
}

#[test]
fn visiveis_do_mais_novo_e_selecao() {
    let hist = vec![
        registro("1", "porta", "a", "barra"),
        registro("2", "porta", "b", "ok"),
        registro("3", "porta", "c", "barra"),
    ];
    assert_eq!(visiveis(&hist, Filtro::TODOS), vec![2, 1, 0]);
    let barrados = visiveis(&hist, Filtro::TODOS.com_efeito(Some("barra")));
    assert_eq!(barrados, vec![2, 0]);
    let alvo = chave(&hist[0]);
    assert_eq!(posicao_da_selecao(&hist, &barrados, Some(&alvo)), Some(1));
    let fora = chave(&hist[1]);
    assert_eq!(posicao_da_selecao(&hist, &barrados, Some(&fora)), None);
    assert_eq!(posicao_da_selecao(&hist, &barrados, None), None);
}

#[test]
fn kpis_de_24h_na_ordem_das_cabecas() {
    let agora = 1_800_000_000.0;
    let recente = now_iso(agora - 3600.0);
    let velho = now_iso(agora - 48.0 * 3600.0);
    let hist = vec![
        registro(&recente, "vigilia", "v", "barra"),
        registro(&recente, "porta", "p", "barra"),
        registro(&recente, "porta", "p", "ok"),
        registro(&velho, "porta", "p", "barra"),
    ];
    let k = kpis(&hist, agora);
    assert_eq!(
        k.iter().map(|k| k.cabeca).collect::<Vec<_>>(),
        CABECAS.to_vec()
    );
    assert_eq!((k[0].vereditos, k[0].barrados), (2, 1));
    assert_eq!((k[1].vereditos, k[1].barrados), (0, 0));
    assert_eq!((k[2].vereditos, k[2].barrados), (1, 1));
}

fn guarda(cab: Cabeca, id: &str, json: Value) -> Guarda {
    let mut g = dict(json);
    g.insert("cabeca".to_owned(), json!(cab.as_str()));
    g.insert("id".to_owned(), json!(id));
    Guarda::try_from(g).unwrap()
}

#[test]
fn guardas_por_cabeca() {
    let guardas = vec![
        guarda(
            Cabeca::Porta,
            "p1",
            json!({"tipo": "exec", "momentos": ["push", "done"], "cmd": ["checks/p1.sh", "-q"]}),
        ),
        guarda(
            Cabeca::Limiar,
            "l1",
            json!({"tipo": "regra", "momentos": ["push"], "dono": "vigilia", "titulo": "Regra",
                   "descricao": " Confere o DONE. ", "origem": "reference/vigilia.md"}),
        ),
    ];
    let porta = guardas_da_cabeca(&guardas, Cabeca::Porta);
    assert_eq!(
        porta,
        vec![LinhaGuarda {
            id: "p1".to_owned(),
            titulo: "p1".to_owned(),
            tipo: "exec".to_owned(),
            tipo_rotulo: "executa".to_owned(),
            momentos: "push, done".to_owned(),
            cmd: "checks/p1.sh -q".to_owned(),
            mantida_por: None,
            descricao: None,
            origem: None,
        }]
    );
    let l1 = &guardas_da_cabeca(&guardas, Cabeca::Limiar)[0];
    assert_eq!(l1.cmd, "—");
    assert_eq!(l1.titulo, "Regra");
    assert_eq!(l1.tipo_rotulo, "só regra escrita");
    assert_eq!(
        l1.mantida_por.as_deref(),
        Some("regra mantida pela Vigília")
    );
    assert_eq!(l1.descricao.as_deref(), Some("Confere o DONE."));
    assert_eq!(l1.origem.as_deref(), Some("reference/vigilia.md"));
    assert!(guardas_da_cabeca(&guardas, Cabeca::Vigilia).is_empty());
}

#[test]
fn erros_agrupados_na_ordem_das_cabecas() {
    let erros = vec![
        "vigilia/x.json: tipo".to_owned(),
        "solto".to_owned(),
        "porta/a.json: momentos".to_owned(),
        "porta/b.json: cmd".to_owned(),
    ];
    let g = erros_por_cabeca(&erros);
    assert_eq!(
        g.iter()
            .map(|(n, e)| (n.as_str(), e.len()))
            .collect::<Vec<_>>(),
        [("Porta", 2), ("Vigília", 1), ("Registro", 1)]
    );
}

#[test]
fn origem_env_vence_config_env_que_vence_padrao() {
    assert_eq!(chave_do_modo(Cabeca::Limiar), "HADES_CERBERUS_LIMIAR");
    assert_eq!(origem(true, true), Origem::Env);
    assert_eq!(origem(true, false), Origem::Env);
    assert_eq!(origem(false, true), Origem::ConfigEnv);
    assert_eq!(origem(false, false), Origem::Padrao);
}

#[test]
fn modos_e_rodapes() {
    assert_eq!(rotulo_do_modo(Modo::Barra), ("barra", Tone::Bad));
    assert_eq!(rotulo_do_modo(Modo::Avisa), ("avisa", Tone::Warn));
    assert_eq!(rotulo_do_modo(Modo::Off), ("desligado", Tone::Neutral));
    assert_eq!(rodape_dos_vereditos(1), "1 veredito");
    assert_eq!(rodape_dos_vereditos(3), "3 vereditos");
    assert_eq!(rodape_das_guardas(2, 0), "2 guardas");
    assert_eq!(rodape_das_guardas(1, 1), "1 guarda · 1 erro");
}

fn excecao(v: Value) -> cerberus_core::modelo::Excecao {
    cerberus_core::modelo::Excecao(v)
}

#[test]
fn contador_de_abertas_no_singular_e_no_plural() {
    assert_eq!(contador_abertas(0), "0 abertas");
    assert_eq!(contador_abertas(1), "1 aberta");
    assert_eq!(contador_abertas(2), "2 abertas");
}

#[test]
fn linha_de_excecao_aberta_expirada_e_usada() {
    let base = json!({
        "id": "e1", "cabeca": "porta", "guarda": "segredo", "momento": "push",
        "motivo": "falso positivo em fixture", "expira": 2000.0, "por": "dono",
    });
    let aberta = linha_excecao(&excecao(base.clone()), 1000.0);
    assert_eq!(aberta.estado, "aberta");
    assert_eq!(aberta.tom, Tone::Warn);
    assert_eq!(aberta.alvo, "porta/segredo @push");
    assert_eq!(aberta.id, "e1");
    assert_eq!(aberta.motivo, "falso positivo em fixture");
    assert_eq!(aberta.por, "dono");
    assert_eq!(aberta.celulas().len(), COLUNAS_EXCECOES.len());
    assert_eq!(COLUNAS_EXCECOES[4], "Por");
    assert!(!aberta.prazo.is_empty());

    let expirada = linha_excecao(&excecao(base.clone()), 3000.0);
    assert_eq!(
        (expirada.estado.as_str(), expirada.tom),
        ("expirada", Tone::Neutral)
    );

    let mut usada = base.clone();
    usada["usada"] = json!("a7");
    usada["alvo"] = json!({"pr": "1234", "repo": "acme/demo"});
    let l = linha_excecao(&excecao(usada), 1000.0);
    assert_eq!(l.estado, "usada em a7");
    assert_eq!(l.alvo, "porta/segredo @push pr=1234 repo=acme/demo");
    assert_eq!(l.celulas()[4], "dono");
    assert_eq!(l.celulas()[5], "usada em a7");

    let mut alvo_vazio = base;
    alvo_vazio["alvo"] = json!({});
    assert_eq!(
        linha_excecao(&excecao(alvo_vazio.clone()), 1000.0).alvo,
        "porta/segredo @push"
    );
    assert_eq!(
        abertas(
            &[excecao(alvo_vazio), excecao(json!({"expira": 1.0}))],
            1000.0
        ),
        1
    );
}

#[test]
fn motivo_e_validade_seguem_o_core() {
    assert!(erro_do_motivo("123456789").is_some());
    assert!(erro_do_motivo("   12345678  ").is_some());
    assert_eq!(erro_do_motivo("1234567890"), None);
    assert_eq!(erro_do_motivo(&"x".repeat(500)), None);
    assert!(
        erro_do_motivo(&"x".repeat(501))
            .unwrap()
            .contains("10 a 500")
    );

    assert_eq!(ttl_em_horas(" 24 ", 72), Ok(24));
    assert_eq!(ttl_em_horas("72", 72), Ok(72));
    for ruim in ["0", "73", "-1", "+5", "1.5", "", "x"] {
        assert!(ttl_em_horas(ruim, 72).is_err(), "{ruim}");
    }
    assert_eq!(
        pares_do_alvo(" repo=acme/demo  pr=1234 "),
        ["repo=acme/demo", "pr=1234"]
    );
}

#[test]
fn escolha_troca_cabeca_e_guarda() {
    let guardas = vec![
        guarda(
            Cabeca::Porta,
            "p1",
            json!({"tipo": "exec", "momentos": ["push", "done"], "cmd": ["checks/p1.sh"]}),
        ),
        guarda(
            Cabeca::Porta,
            "p2",
            json!({"tipo": "regra", "momentos": ["done"]}),
        ),
        guarda(
            Cabeca::Limiar,
            "l1",
            json!({"tipo": "regra", "momentos": ["push"]}),
        ),
    ];
    let mut e = Escolha::de("porta", "p1", "done").unwrap();
    assert!(e.completa());
    assert_eq!(Escolha::de("nada", "p1", "push"), None);
    assert_eq!(Escolha::de("porta", "", "").unwrap(), Escolha::default());

    e.trocar_guarda(&guardas[1]);
    assert_eq!(
        (e.guarda.as_deref(), e.momento.as_deref()),
        (Some("p2"), Some("done"))
    );
    e.trocar_guarda(&guardas[0]);
    assert_eq!(e.momento.as_deref(), Some("done"));
    assert_eq!(momentos_da_escolha(&guardas, &e), ["push", "done"]);

    e.trocar_cabeca(Cabeca::Porta);
    assert!(e.completa());
    e.trocar_cabeca(Cabeca::Limiar);
    assert_eq!(
        (e.cabeca, e.guarda.clone(), e.momento.clone()),
        (Cabeca::Limiar, None, None)
    );
    assert!(momentos_da_escolha(&guardas, &e).is_empty());

    let ids = |v: Vec<&Guarda>| v.into_iter().map(|g| g.id.clone()).collect::<Vec<_>>();
    assert_eq!(
        ids(guardas_da_escolha(&guardas, Cabeca::Porta, false)),
        ["p1", "p2"]
    );
    assert_eq!(
        ids(guardas_da_escolha(&guardas, Cabeca::Porta, true)),
        ["p1"]
    );
}

#[test]
fn resultado_do_ensaio_mascara_evidencia_e_detalhe() {
    let v = cerberus_core::modelo::Veredito(registro("t", "porta", "g", "barra"));
    let r = resultado_do_ensaio(&v);
    assert_eq!((r.rotulo, r.tom), ("barra", Tone::Bad));
    assert_eq!(r.evidencia, ["src/a.rs:4: API_KEY=●●●●●●●●"]);
    assert!(!r.detalhe.as_deref().unwrap().contains("xyz"));

    let ok = resultado_do_ensaio(&cerberus_core::modelo::Veredito(dict(
        json!({"resultado": "ok", "evidencia": [{"conferido": "nada"}], "detalhe": ""}),
    )));
    assert_eq!((ok.rotulo, ok.tom), ("passa", Tone::Ok));
    assert_eq!(ok.evidencia, ["nada"]);
    assert_eq!(ok.detalhe, None);
    let aviso = resultado_do_ensaio(&cerberus_core::modelo::Veredito(dict(
        json!({"resultado": "aviso"}),
    )));
    assert_eq!((aviso.rotulo, aviso.evidencia.len()), ("aviso", 0));
}
