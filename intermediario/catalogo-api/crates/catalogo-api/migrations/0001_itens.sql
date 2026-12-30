CREATE TABLE itens (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    nome TEXT NOT NULL CONSTRAINT itens_nome_unico UNIQUE
        CHECK (char_length(btrim(nome)) > 0),
    preco_centavos BIGINT NOT NULL CONSTRAINT itens_preco_positivo
        CHECK (preco_centavos > 0),
    criado_em TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_itens_nome ON itens (nome);
