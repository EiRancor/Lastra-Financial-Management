#![forbid(unsafe_code)]

//! Núcleo de lógica do Lastra Gerenciamento Financeiro.
//! Sem dependências de interface gráfica.

/// Título principal exibido na interface.
pub fn app_title() -> &'static str {
    "Lastra Gerenciamento Financeiro"
}

/// Subtítulo exibido no cabeçalho.
pub fn app_subtitle() -> &'static str {
    "Painel de acumulação"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_matches_spec() {
        assert_eq!(app_title(), "Lastra Gerenciamento Financeiro");
        assert_eq!(app_subtitle(), "Painel de acumulação");
    }
}
