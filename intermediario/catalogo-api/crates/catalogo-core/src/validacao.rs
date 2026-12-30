//! Macro de validação que acumula erros de campo.

/// Acumula erros de validação de vários campos antes de devolver o resultado.
///
/// Cada argumento é uma expressão `(campo, Result<(), String>)`. Se qualquer
/// campo falhar, o macro devolve `Err(Vec<ErroValidacao>)` com todos os erros
/// na ordem em que foram avaliados.
#[macro_export]
macro_rules! validar_campos {
    ($($campo:expr => $resultado:expr),+ $(,)?) => {{
        let mut erros = Vec::new();
        $(
            if let Err(mensagem) = $resultado {
                erros.push($crate::ErroValidacao {
                    campo: ($campo).to_owned(),
                    mensagem: mensagem.to_string(),
                });
            }
        )+
        if erros.is_empty() {
            Ok(())
        } else {
            Err(erros)
        }
    }};
}

#[cfg(test)]
mod tests {
    #[test]
    fn acumula_erros_de_todos_os_campos() {
        let erro = validar_campos! {
            "nome" => Err::<(), _>("vazio"),
            "preco" => Err::<(), _>("menor que zero"),
        }
        .expect_err("deve falhar");

        assert_eq!(erro.len(), 2);
        assert_eq!(erro[0].campo, "nome");
        assert_eq!(erro[1].campo, "preco");
    }

    #[test]
    fn aceita_quando_todos_os_campos_passam() {
        assert!(validar_campos! { "nome" => Ok::<(), &str>(()) }.is_ok());
    }
}
