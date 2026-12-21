//! Tela Cabeças: o cartão de cada cabeça, os blocos da Porta, do Limiar e da Vigília e "O que cada guarda barrou",
//! na ordem da página Cerberus do painel web. Os números vêm prontos de [`crate::vm`]; aqui só o desenho.

use gpui::{
    AnyElement, Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div, px,
};
use hades_ui::components::{
    Button, ButtonKind, ButtonSize, Card, Dot, EmptyState, Page, PageHeader,
};
use hades_ui::icons::IconName;
use hades_ui::tokens::{FONT_MONO, size, space};
use hades_ui::{Palette, Tone, palette};

use super::CerberusView;
use crate::service::Dados;
use crate::vm::{self, CABECAS, LinhaGuarda, Tela};

/// Abaixo disso o cartão da cabeça desce para a linha de baixo em vez de espremer o texto.
const LARGURA_MIN_DO_CARTAO: f32 = 260.0;

/// Altura do traço por tom (`TRACO`, `kit/panel/ui/app.tsx:1089`): o que barrou é o mais alto.
fn altura_do_traco(tom: Tone) -> f32 {
    match tom {
        Tone::Bad => 16.0,
        Tone::Warn => 12.0,
        _ => 10.0,
    }
}

/// Um traço por veredito, na altura e na cor do efeito (`Tracos` do painel; não existe no Hades-UI v0.3.1).
fn tracos(tons: &[Tone], p: Palette) -> Div {
    let mut linha = div()
        .flex()
        .flex_wrap()
        .items_end()
        .h(px(16.0))
        .gap(px(2.0))
        .overflow_hidden();
    for tom in tons {
        let cor = match tom {
            Tone::Neutral => p.border_strong,
            t => p.tone(*t),
        };
        linha = linha.child(div().w(px(3.0)).h(px(altura_do_traco(*tom))).bg(cor));
    }
    linha
}

fn meta(texto: impl Into<SharedString>, p: Palette) -> Div {
    div()
        .text_size(px(size::META))
        .text_color(p.muted_fg)
        .child(texto.into())
}

fn mono(texto: impl Into<SharedString>) -> Div {
    div().font_family(FONT_MONO).child(texto.into())
}

/// Ponto e palavra do efeito: a cor nunca é o único sinal.
fn efeito(id: SharedString, rotulo: &'static str, tom: Tone, p: Palette) -> Div {
    let mut palavra = div().child(rotulo);
    palavra = match tom {
        Tone::Bad => palavra.text_color(p.bad).font_weight(FontWeight::SEMIBOLD),
        Tone::Warn => palavra.text_color(p.warn),
        Tone::Neutral => palavra.text_color(p.muted_fg),
        _ => palavra,
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.0))
        .child(Dot::new(id, tom).pulse(false))
        .child(palavra)
}

fn com_borda(el: Div, p: Palette) -> Div {
    el.border_b_1().border_color(p.border)
}

/// Uma guarda como a página web lista (`GuardRow`): título e tipo, id, momentos, comando, quem mantém a regra,
/// descrição e origem. Serve à tela Guardas e à lista do cartão da cabeça.
pub(super) fn linha_da_guarda(l: &LinhaGuarda, p: Palette) -> Div {
    let mut sub = div()
        .flex()
        .flex_wrap()
        .items_baseline()
        .gap_x(px(space::SM))
        .text_size(px(size::META))
        .text_color(p.muted_fg)
        .child(mono(l.id.clone()).text_color(p.fg))
        .child(l.momentos.clone());
    if l.cmd != "—" {
        sub = sub.child(mono(l.cmd.clone()));
    }
    if let Some(m) = &l.mantida_por {
        sub = sub.child(m.clone());
    }
    let mut linha = div()
        .flex()
        .flex_col()
        .min_w_0()
        .gap(px(space::XS))
        .py(px(10.0))
        .child(
            div()
                .flex()
                .items_baseline()
                .justify_between()
                .gap(px(space::MD))
                .child(
                    div()
                        .min_w_0()
                        .text_size(px(size::LABEL))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(l.titulo.clone()),
                )
                .child(meta(l.tipo_rotulo.clone(), p).flex_none()),
        )
        .child(sub);
    if let Some(d) = &l.descricao {
        linha = linha.child(meta(d.clone(), p));
    }
    if let Some(o) = &l.origem {
        linha = linha.child(
            div()
                .flex()
                .gap(px(space::XS))
                .text_size(px(size::META))
                .text_color(p.muted_fg)
                .child("origem")
                .child(mono(o.clone()).min_w_0()),
        );
    }
    com_borda(linha, p)
}

/// Evidências em lista, uma por linha.
fn lista_de_evidencia(itens: &[String], p: Palette) -> Div {
    let mut lista = div().flex().flex_col().gap(px(2.0));
    for e in itens {
        lista = lista.child(
            div()
                .text_size(px(size::META))
                .text_color(p.fg)
                .child(e.clone()),
        );
    }
    lista
}

impl CerberusView {
    fn modo_de(
        &self,
        d: &Dados,
        cab: cerberus_core::modelo::Cabeca,
    ) -> Option<cerberus_core::modelo::Modo> {
        d.modos
            .as_ref()
            .ok()
            .and_then(|c| c.iter().find(|c| c.cabeca == cab))
            .map(|c| c.modo)
    }

    fn cartao_da_cabeca(&self, d: &Dados, i: usize, cx: &mut Context<Self>) -> AnyElement {
        let p = palette(cx);
        let cab = CABECAS[i];
        let c = vm::cartao_cabeca(
            cab,
            &d.guardas,
            &d.historico,
            self.modo_de(d, cab),
            d.agora_s,
        );
        let aberta = self.guardas_abertas[i];
        let ir = cx.entity();
        let modo = div()
            .flex()
            .items_center()
            .gap(px(6.0))
            .child(
                Dot::new(
                    SharedString::from(format!("modo-{}", cab.as_str())),
                    c.modo_tom,
                )
                .pulse(false),
            )
            .child(
                Button::new(
                    SharedString::from(format!("ir-modo-{}", cab.as_str())),
                    c.modo.clone(),
                )
                .kind(ButtonKind::Link)
                .size(ButtonSize::Xs)
                .on_click(move |_, _, cx| {
                    ir.update(cx, |v, cx| {
                        v.mudar_tela(Tela::Modos, cx);
                        cx.notify();
                    })
                }),
            );
        let mut estado = div().text_size(px(size::BODY)).child(
            div().flex().flex_wrap().gap_x(px(4.0)).child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(c.estado.clone()),
            ),
        );
        for r in &c.estado_resto {
            estado = estado.child(meta(format!("· {r}"), p).text_size(px(size::BODY)));
        }
        let estado = estado.flex().flex_wrap().gap_x(px(4.0));
        let mut cartao = Card::new()
            .object()
            .title(cab.nome())
            .description(c.aspecto)
            .child(modo)
            .child(estado);
        if let Some(legenda) = &c.legenda {
            let mut l = div()
                .flex()
                .flex_wrap()
                .text_size(px(size::META))
                .text_color(p.muted_fg)
                .child(legenda.clone());
            if c.barrou > 0 {
                l = l.child(
                    div()
                        .text_color(p.bad)
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(format!(" · {} barrou", c.barrou)),
                );
            }
            if c.avisou > 0 {
                l = l.child(format!(" · {} avisou", c.avisou));
            }
            cartao = cartao.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(tracos(&c.tracos, p))
                    .child(l),
            );
        }
        if c.guardas.is_empty() {
            cartao = cartao.child(meta("Nenhuma guarda registrada nesta cabeça.", p));
        } else {
            let e = cx.entity();
            let botao = Button::new(
                SharedString::from(format!("ver-guardas-{}", cab.as_str())),
                vm::ver_guardas(c.guardas.len(), aberta),
            )
            .kind(ButtonKind::Ghost)
            .size(ButtonSize::Xs)
            .icon(if aberta {
                IconName::ChevronUp
            } else {
                IconName::ChevronDown
            })
            .on_click(move |_, _, cx| {
                e.update(cx, |v, cx| {
                    v.guardas_abertas[i] = !v.guardas_abertas[i];
                    cx.notify();
                })
            });
            let mut bloco = div().flex().flex_col().child(div().flex().child(botao));
            if aberta {
                let mut lista = div()
                    .flex()
                    .flex_col()
                    .mt(px(space::SM))
                    .border_t_1()
                    .border_color(p.border);
                for g in &c.guardas {
                    lista = lista.child(linha_da_guarda(g, p));
                }
                bloco = bloco.child(lista);
            }
            cartao = cartao.child(bloco);
        }
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(LARGURA_MIN_DO_CARTAO))
            .child(cartao)
            .into_any_element()
    }

    fn bloco_da_porta(&self, d: &Dados, p: Palette) -> Card {
        let b = vm::bloco_porta(&d.guardas, &d.historico, d.agora_s);
        let modo = self
            .modo_de(d, cerberus_core::modelo::Cabeca::Porta)
            .map_or("—", |m| m.as_str());
        let mut cartao = Card::new()
            .title("Porta: o que saiu hoje (UTC)")
            .meta(format!("modo {modo}"));
        if !b.saidas.is_empty() {
            let mut faixa = div().flex().flex_wrap().bg(p.popover);
            let n = b.saidas.len();
            for (i, s) in b.saidas.iter().enumerate() {
                let mut partes = div()
                    .flex()
                    .flex_wrap()
                    .gap_x(px(space::SM))
                    .text_size(px(size::META));
                for (texto, tom) in &s.partes {
                    let parte = div().child(texto.clone());
                    partes = partes.child(match tom {
                        Tone::Bad => parte.text_color(p.bad).font_weight(FontWeight::SEMIBOLD),
                        Tone::Neutral => parte.text_color(p.muted_fg),
                        t => parte.text_color(p.tone(*t)),
                    });
                }
                let mut celula = div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(160.0))
                    .gap(px(space::XS))
                    .px(px(space::LG))
                    .py(px(space::MD))
                    .child(meta(s.nome, p))
                    .child(
                        div()
                            .text_size(px(size::DISPLAY))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(s.total.to_string()),
                    )
                    .child(partes);
                if i + 1 < n {
                    celula = celula.border_r_1().border_color(p.border);
                }
                faixa = faixa.child(celula);
            }
            cartao = cartao.child(faixa);
        }
        if let Some(c) = b.calados {
            cartao = cartao.child(meta(c, p).text_size(px(size::BODY)));
        }
        let mut lista = div().flex().flex_col();
        for (i, l) in b.linhas.iter().enumerate() {
            lista = lista.child(com_borda(
                div()
                    .flex()
                    .items_start()
                    .gap(px(space::LG))
                    .py(px(10.0))
                    .child(div().w(px(112.0)).flex_none().child(efeito(
                        SharedString::from(format!("porta-{i}")),
                        l.efeito,
                        l.tom,
                        p,
                    )))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w_0()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_size(px(size::LABEL))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(l.titulo.clone()),
                            )
                            .child(meta(l.sub.clone(), p)),
                    ),
                p,
            ));
        }
        cartao.child(lista)
    }

    fn bloco_do_limiar(&self, d: &Dados, p: Palette) -> Card {
        let b = vm::bloco_limiar(&d.guardas, &d.historico, d.agora_s);
        let cartao = Card::new()
            .title("Limiar: o que tentou entrar")
            .meta(b.resumo.clone());
        if b.plugins.is_empty() {
            return cartao.child(
                EmptyState::new("Nenhum plugin avaliado ainda")
                    .hint("Instalar, atualizar ou religar um plugin passa por aqui."),
            );
        }
        let mut lista = div().flex().flex_col();
        for (i, pl) in b.plugins.iter().enumerate() {
            let mut cabecalho = div()
                .flex()
                .flex_wrap()
                .items_baseline()
                .gap_x(px(space::MD))
                .child(div().text_size(px(size::BODY)).child(pl.nome.clone()))
                .child(meta(pl.op.clone(), p));
            if let Some(c) = &pl.commit {
                cabecalho = cabecalho.child(
                    mono(c.clone())
                        .text_size(px(size::META))
                        .text_color(p.muted_fg),
                );
            }
            cabecalho = cabecalho
                .child(div().flex_1())
                .child(meta(pl.quando.clone(), p));
            let mut vs = div().flex().flex_col().gap(px(space::SM)).pl(px(space::LG));
            for (j, v) in pl.vereditos.iter().enumerate() {
                let mut item = div().flex().flex_col().min_w_0().gap(px(2.0)).child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_x(px(space::MD))
                        .text_size(px(size::LABEL))
                        .child(efeito(
                            SharedString::from(format!("limiar-{i}-{j}")),
                            v.efeito,
                            v.tom,
                            p,
                        ))
                        .child(mono(v.guarda.clone())),
                );
                if let Some(det) = &v.detalhe {
                    item = item.child(meta(det.clone(), p));
                }
                item = item.child(lista_de_evidencia(&v.evidencia, p));
                vs = vs.child(item);
            }
            lista = lista.child(com_borda(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .gap(px(space::SM))
                    .py(px(space::MD))
                    .child(cabecalho)
                    .child(vs),
                p,
            ));
        }
        cartao.child(lista)
    }

    fn bloco_da_vigilia(&self, d: &Dados, cx: &mut Context<Self>) -> Card {
        let p = palette(cx);
        let modo = self.modo_de(d, cerberus_core::modelo::Cabeca::Vigilia);
        let b = vm::bloco_vigilia(&d.guardas, &d.historico, modo, d.agora_s);
        let cartao = Card::new()
            .title("Vigília: auditoria do DONE e coerência")
            .description(b.descricao.clone());
        if b.linhas.is_empty() {
            return cartao.child(
                EmptyState::new("Nenhuma guarda executável na Vigília")
                    .hint("As regras só escritas não entram na calibração."),
            );
        }
        const NUM: f32 = 84.0;
        const MOMENTOS: f32 = 132.0;
        let titulo = |t: &str| {
            div()
                .text_size(px(size::MICRO))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.muted_fg)
                .child(t.to_uppercase())
        };
        let cabecalho = com_borda(
            div()
                .flex()
                .items_center()
                .h(px(40.0))
                .gap(px(space::SM))
                .child(titulo("Guarda").flex_1().min_w_0())
                .child(titulo("Momentos").w(px(MOMENTOS)).flex_none())
                .child(
                    titulo(b.colunas[0])
                        .w(px(NUM))
                        .flex_none()
                        .flex()
                        .justify_end(),
                )
                .child(
                    titulo(b.colunas[1])
                        .w(px(NUM))
                        .flex_none()
                        .flex()
                        .justify_end(),
                )
                .child(
                    titulo(b.colunas[2])
                        .w(px(NUM))
                        .flex_none()
                        .flex()
                        .justify_end(),
                )
                .child(
                    titulo("Último problema")
                        .flex_1()
                        .min_w_0()
                        .pl(px(space::MD)),
                ),
            p,
        );
        let mut tabela = div()
            .flex()
            .flex_col()
            .text_size(px(size::LABEL))
            .child(cabecalho);
        for c in &b.linhas {
            let aberta = self.calibracao_aberta.as_deref() == Some(c.id.as_str());
            let numero = |n: usize, tom: Option<Tone>| {
                let el = div()
                    .w(px(NUM))
                    .flex_none()
                    .flex()
                    .justify_end()
                    .child(n.to_string());
                match tom {
                    Some(Tone::Bad) if n > 0 => {
                        el.text_color(p.bad).font_weight(FontWeight::SEMIBOLD)
                    }
                    Some(t) if n > 0 => el.text_color(p.tone(t)),
                    _ => el.text_color(p.muted_fg),
                }
            };
            let mut barra = div()
                .w(px(NUM))
                .flex_none()
                .flex()
                .flex_col()
                .items_end()
                .child(numero(c.barra, Some(Tone::Bad)));
            if let Some(inv) = c.invalidos_texto() {
                barra = barra.child(meta(inv, p).text_color(p.warn));
            }
            let problema = match &c.problema {
                None => div().text_color(p.muted_fg).child("—"),
                Some(pr) if aberta => lista_de_evidencia(&pr.evidencia, p),
                Some(pr) => {
                    let mut el = div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(div().child(pr.resumo.clone()));
                    if let Some(onde) = &pr.onde {
                        el = el.child(
                            mono(onde.clone())
                                .text_size(px(size::META))
                                .text_color(p.muted_fg),
                        );
                    }
                    el.child(meta(pr.quando.clone(), p))
                }
            };
            let mut guarda = div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(mono(c.id.clone()));
            if !c.titulo.is_empty() {
                guarda = guarda.child(meta(c.titulo.clone(), p));
            }
            if let Some(desc) = &c.descricao {
                guarda = guarda.child(meta(desc.clone(), p));
            }
            let id = c.id.clone();
            let mut fila = com_borda(
                div()
                    .flex()
                    .items_start()
                    .gap(px(space::SM))
                    .py(px(space::SM))
                    .child(guarda.flex_1().min_w_0())
                    .child(meta(c.momentos.clone(), p).w(px(MOMENTOS)).flex_none())
                    .child(numero(c.ok, None))
                    .child(numero(c.aviso, Some(Tone::Warn)))
                    .child(barra)
                    .child(problema.flex_1().min_w_0().pl(px(space::MD))),
                p,
            );
            if aberta {
                fila = fila.bg(p.accent);
            }
            tabela = tabela.child(
                fila.id(SharedString::from(format!("calibracao-{}", c.id)))
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.hover))
                    .on_click(cx.listener(move |v, _, _, cx| {
                        v.calibracao_aberta = if v.calibracao_aberta.as_deref() == Some(id.as_str())
                        {
                            None
                        } else {
                            Some(id.clone())
                        };
                        cx.notify();
                    })),
            );
        }
        cartao.child(tabela)
    }

    fn bloco_dos_barrados(&self, d: &Dados, p: Palette) -> Card {
        let lista = vm::barrados(&d.historico, d.agora_s);
        let mut cartao = Card::new()
            .title("O que cada guarda barrou")
            .meta(vm::resumo_dos_barrados(&lista));
        let mut itens = div().flex().flex_col();
        for b in &lista {
            itens = itens.child(com_borda(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .gap(px(6.0))
                    .py(px(space::MD))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_baseline()
                            .gap_x(px(space::MD))
                            .child(mono(b.guarda.clone()).text_size(px(size::LABEL)))
                            .child(
                                div()
                                    .text_color(p.bad)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(format!("{}×", b.vezes)),
                            )
                            .child(div().flex_1())
                            .child(meta(b.ultimo.clone(), p)),
                    )
                    .child(lista_de_evidencia(&b.evidencia, p)),
                p,
            ));
        }
        if !lista.is_empty() {
            cartao = cartao.child(itens);
        }
        cartao
    }

    pub(super) fn tela_cabecas(&self, cx: &mut Context<Self>) -> Page {
        let cabecalho = PageHeader::new("Cabeças")
            .subtitle("O que cada cabeça viu e barrou")
            .description("Modo, guardas e os vereditos recentes de cada cabeça; abaixo, o bloco de cada uma e o que cada guarda barrou.")
            .action(self.botao_recarregar(cx));
        let pagina = Page::new("pagina-cabecas").header(cabecalho);
        let Some(d) = &self.dados else {
            return pagina.child(self.esqueleto("cabecas"));
        };
        let p = palette(cx);
        let mut linha = div()
            .flex()
            .flex_wrap()
            .items_start()
            .gap(px(space::LG))
            .min_w_0();
        for i in 0..CABECAS.len() {
            linha = linha.child(self.cartao_da_cabeca(d, i, cx));
        }
        pagina
            .child(linha)
            .child(self.bloco_da_porta(d, p))
            .child(self.bloco_do_limiar(d, p))
            .child(self.bloco_da_vigilia(d, cx))
            .child(self.bloco_dos_barrados(d, p))
    }
}
