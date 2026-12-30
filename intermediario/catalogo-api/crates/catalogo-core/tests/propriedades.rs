//! Testes de propriedade do domínio do catálogo.
//!
//! Cobrem entradas arbitrárias para nome e preço, incluindo trim, limite de
//! caracteres, valores zero/negativos e acúmulo de erros.

use catalogo_core::{NovoItem, TAMANHO_MAXIMO_NOME};
use proptest::prelude::*;

fn texto_arbitrario(maximo: usize) -> impl Strategy<Value = String> {
    prop::collection::vec(
        prop_oneof![
            Just('a'),
            Just('Z'),
            Just('0'),
            Just(' '),
            Just('\t'),
            Just('é'),
            Just('中'),
        ],
        0..=maximo,
    )
    .prop_map(|caracteres| caracteres.into_iter().collect())
}

proptest! {
    #[test]
    fn item_aceita_nome_valido_e_preco_positivo(
        nome in texto_arbitrario(TAMANHO_MAXIMO_NOME),
        preco in 1_i64..=100_000_000,
    ) {
        let limpo = nome.trim();
        prop_assume!(!limpo.is_empty() && limpo.chars().count() <= TAMANHO_MAXIMO_NOME);

        let item = NovoItem::novo(&nome, preco);
        prop_assert!(item.validar().is_ok());
        prop_assert_eq!(item.nome_normalizado(), limpo);
    }

    #[test]
    fn nome_apenas_com_espacos_e_rejeitado(nome in "\\s{0,20}") {
        let item = NovoItem::novo(nome.as_str(), 100);
        match item.validar() {
            Err(erros) => {
                prop_assert!(erros.iter().any(|erro| erro.campo == "nome"));
            }
            Ok(()) => prop_assert!(false, "nome vazio deve falhar"),
        }
    }

    #[test]
    fn nome_acima_do_limite_e_rejeitado(
        tamanho in (TAMANHO_MAXIMO_NOME + 1)..=(TAMANHO_MAXIMO_NOME + 50),
    ) {
        let nome = "a".repeat(tamanho);
        let erro = NovoItem::novo(&nome, 100)
            .validar()
            .expect_err("nome acima do limite deve falhar");
        prop_assert!(erro.iter().any(|e| e.campo == "nome"));
    }

    #[test]
    fn preco_nao_positivo_e_rejeitado(preco in -1_000_000_i64..=0) {
        let erro = NovoItem::novo("Café", preco)
            .validar()
            .expect_err("preço deve ser positivo");
        prop_assert!(erro.iter().any(|e| e.campo == "precoCentavos"));
    }

    #[test]
    fn erros_de_nome_e_preco_sao_acumulados(preco in -100_i64..=0) {
        let erro = NovoItem::novo("   ", preco)
            .validar()
            .expect_err("dois campos inválidos devem falhar");
        prop_assert_eq!(erro.len(), 2);
        prop_assert_eq!(&erro[0].campo, "nome");
        prop_assert_eq!(&erro[1].campo, "precoCentavos");
    }
}
