//! Benchmark de validação e serialização do domínio do catálogo.

use std::hint::black_box;

use catalogo_core::NovoItem;
use criterion::{Criterion, criterion_group, criterion_main};

fn validar(c: &mut Criterion) {
    let item = NovoItem::novo("Café especial", 3490);
    c.bench_function("validar_item", |b| {
        b.iter(|| {
            let resultado = black_box(&item).validar();
            black_box(resultado)
        });
    });
}

fn serializar(c: &mut Criterion) {
    let item = catalogo_core::Item {
        id: 42,
        nome: "Café especial".to_owned(),
        preco_centavos: 3490,
    };
    c.bench_function("serializar_item_json", |b| {
        b.iter(|| {
            let json = serde_json::to_string(black_box(&item)).expect("serialização");
            black_box(json)
        });
    });
}

criterion_group!(benches, validar, serializar);
criterion_main!(benches);
