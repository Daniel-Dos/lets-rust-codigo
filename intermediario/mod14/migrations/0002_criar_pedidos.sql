CREATE TABLE pedidos (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    sku TEXT NOT NULL
        CONSTRAINT pedidos_sku_fk REFERENCES produtos(sku) ON DELETE RESTRICT,
    quantidade INTEGER NOT NULL
        CONSTRAINT pedidos_quantidade_positiva CHECK (quantidade > 0),
    criado_em TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX pedidos_sku_idx ON pedidos (sku);
