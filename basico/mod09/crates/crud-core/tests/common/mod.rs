// crates/crud-core/tests/common/mod.rs
// Em `tests/`, um subdiretório `common/` não vira um crate de teste próprio.
//
// Arquivo adaptado: reúne os helpers dos dois snippets de `tests/common/mod.rs`
// do módulo (aula de integração e laboratório) em um único módulo compartilhado.

use crud_core::{Produto, Repositorio};

pub fn repositorio_com_produtos() -> Repositorio {
    let mut repo = Repositorio::novo();
    repo.inserir(Produto::novo(1, "Teclado", 150.0).unwrap());
    repo.inserir(Produto::novo(2, "Mouse", 80.0).unwrap());
    repo
}

pub fn repositorio_vazio() -> Repositorio {
    Repositorio::novo()
}
