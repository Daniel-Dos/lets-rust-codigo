CREATE TABLE produtos (
    sku TEXT PRIMARY KEY,
    nome TEXT NOT NULL,
    preco_centavos BIGINT NOT NULL
        CONSTRAINT produtos_preco_positivo CHECK (preco_centavos > 0),
    estoque INTEGER NOT NULL DEFAULT 0
        CONSTRAINT produtos_estoque_nao_negativo CHECK (estoque >= 0),
    tags JSONB NOT NULL DEFAULT '[]'::jsonb,
    criado_em TIMESTAMPTZ NOT NULL DEFAULT now()
);
