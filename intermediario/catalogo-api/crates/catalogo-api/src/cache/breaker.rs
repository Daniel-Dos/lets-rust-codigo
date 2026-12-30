//! Circuit breaker simples para a dependência opcional de cache.

use std::sync::Mutex;
use std::time::Duration;

use tokio::time::Instant;

/// Estado do circuito.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Estado {
    /// Chamadas passam e falhas são contadas.
    Fechado,
    /// Chamadas curto-circuitam até o tempo de espera terminar.
    Aberto,
    /// Uma chamada de sondagem é permitida.
    MeioAberto,
}

impl Estado {
    fn metrica(self) -> f64 {
        match self {
            Self::Fechado => 0.0,
            Self::MeioAberto => 1.0,
            Self::Aberto => 2.0,
        }
    }
}

struct Controle {
    estado: Estado,
    aberto_ate: Instant,
    falhas_consecutivas: u32,
}

/// Circuit breaker com contagem de falhas e uma sondagem em meio aberto.
pub(crate) struct CircuitBreaker {
    controle: Mutex<Controle>,
    limite_falhas: u32,
    espera: Duration,
}

impl CircuitBreaker {
    pub(crate) fn novo(limite_falhas: u32, espera: Duration) -> Self {
        let breaker = Self {
            controle: Mutex::new(Controle {
                estado: Estado::Fechado,
                aberto_ate: Instant::now(),
                falhas_consecutivas: 0,
            }),
            limite_falhas: limite_falhas.max(1),
            espera,
        };
        breaker.publicar_estado(Estado::Fechado);
        breaker
    }

    #[cfg(test)]
    pub(crate) fn estado(&self) -> Estado {
        self.controle.lock().expect("lock do breaker").estado
    }

    pub(crate) fn permitir(&self) -> Option<bool> {
        let mut controle = self.controle.lock().expect("lock do breaker");
        match controle.estado {
            Estado::Fechado => Some(false),
            Estado::Aberto => {
                if Instant::now() >= controle.aberto_ate {
                    controle.estado = Estado::MeioAberto;
                    self.publicar_estado(Estado::MeioAberto);
                    Some(true)
                } else {
                    None
                }
            }
            Estado::MeioAberto => None,
        }
    }

    pub(crate) fn registrar_sucesso(&self) {
        let mut controle = self.controle.lock().expect("lock do breaker");
        controle.falhas_consecutivas = 0;
        if controle.estado != Estado::Fechado {
            controle.estado = Estado::Fechado;
            self.publicar_estado(Estado::Fechado);
        }
    }

    pub(crate) fn registrar_falha(&self, meio_aberto: bool) {
        let mut controle = self.controle.lock().expect("lock do breaker");
        if meio_aberto {
            self.abrir(&mut controle);
            return;
        }
        controle.falhas_consecutivas = controle.falhas_consecutivas.saturating_add(1);
        if controle.falhas_consecutivas >= self.limite_falhas {
            self.abrir(&mut controle);
        }
    }

    fn abrir(&self, controle: &mut Controle) {
        controle.estado = Estado::Aberto;
        controle.aberto_ate = Instant::now() + self.espera;
        controle.falhas_consecutivas = 0;
        self.publicar_estado(Estado::Aberto);
    }

    fn publicar_estado(&self, estado: Estado) {
        metrics::gauge!("cache_circuit_breaker_estado").set(estado.metrica());
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{CircuitBreaker, Estado};

    #[test]
    fn abre_depois_do_limite_de_falhas() {
        let breaker = CircuitBreaker::novo(2, Duration::from_millis(50));

        assert_eq!(breaker.permitir(), Some(false));
        breaker.registrar_falha(false);
        assert_eq!(breaker.estado(), Estado::Fechado);

        assert_eq!(breaker.permitir(), Some(false));
        breaker.registrar_falha(false);
        assert_eq!(breaker.estado(), Estado::Aberto);
        assert_eq!(breaker.permitir(), None);
    }

    #[tokio::test(start_paused = true)]
    async fn meio_aberto_apos_espera_e_fecha_com_sucesso() {
        let breaker = CircuitBreaker::novo(1, Duration::from_secs(5));

        breaker.registrar_falha(false);
        assert_eq!(breaker.estado(), Estado::Aberto);
        assert_eq!(breaker.permitir(), None);

        tokio::time::advance(Duration::from_secs(5)).await;
        assert_eq!(breaker.permitir(), Some(true));
        assert_eq!(breaker.estado(), Estado::MeioAberto);
        assert_eq!(breaker.permitir(), None);

        breaker.registrar_sucesso();
        assert_eq!(breaker.estado(), Estado::Fechado);
        assert_eq!(breaker.permitir(), Some(false));
    }

    #[tokio::test(start_paused = true)]
    async fn falha_em_meio_aberto_reabre_por_mais_tempo() {
        let breaker = CircuitBreaker::novo(3, Duration::from_secs(10));

        breaker.registrar_falha(false);
        breaker.registrar_falha(false);
        breaker.registrar_falha(false);
        assert_eq!(breaker.estado(), Estado::Aberto);

        tokio::time::advance(Duration::from_secs(10)).await;
        assert_eq!(breaker.permitir(), Some(true));
        breaker.registrar_falha(true);
        assert_eq!(breaker.estado(), Estado::Aberto);
        assert_eq!(breaker.permitir(), None);

        tokio::time::advance(Duration::from_secs(9)).await;
        assert_eq!(breaker.permitir(), None);
        tokio::time::advance(Duration::from_secs(1)).await;
        assert_eq!(breaker.permitir(), Some(true));
    }
}
