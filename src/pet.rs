//! Estado e "física" do mascote. Unidades: pixels físicos da tela; tempo em segundos.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum State {
    Walk,
    Idle,
    Wave,
    Talk,
}

pub struct Bubble {
    pub text: String,
    pub until: f64,
    /// Mostra a lampadinha de "dica".
    pub tip: bool,
}

pub struct Pet {
    /// Centro horizontal (px físicos).
    pub x: f32,
    /// Altura acima do chão (px físicos), > 0 quando segurado/caindo.
    pub lift: f32,
    vy: f32,
    /// +1 direita, -1 esquerda.
    pub dir: f32,
    pub state: State,
    state_until: f64,
    pub bubble: Option<Bubble>,
    pub next_tip_at: f64,
    pub dragging: bool,
    pub paused: bool,
    pub thinking: bool,
    pub sleeping: bool,
    pub dizzy_until: f64,
    // detecção de "chacoalhar"
    shake_last_x: f32,
    shake_dir: f32,
    shake_travel: f32,
    shake_flips: Vec<f64>,
}

pub const TIP_TEXT: &str = "Clique em mim para uma dica!";

impl Pet {
    pub fn new(x: f32, now: f64, first_tip_in: f64) -> Self {
        Self {
            x,
            lift: 0.0,
            vy: 0.0,
            dir: -1.0,
            state: State::Idle,
            state_until: now + 1.5,
            bubble: None,
            next_tip_at: now + first_tip_in,
            dragging: false,
            paused: false,
            thinking: false,
            sleeping: false,
            dizzy_until: 0.0,
            shake_last_x: x,
            shake_dir: 0.0,
            shake_travel: 0.0,
            shake_flips: Vec::new(),
        }
    }

    pub fn is_dizzy(&self, now: f64) -> bool {
        now < self.dizzy_until
    }

    pub fn anim(&self, now: f64) -> &'static str {
        if self.is_dizzy(now) {
            return "dizzy";
        }
        if self.dragging || self.lift > 0.0 {
            return "held";
        }
        if self.sleeping {
            return "sleep";
        }
        if self.thinking {
            return "think";
        }
        match self.state {
            State::Walk => "walk",
            State::Idle => "idle",
            State::Wave => "wave",
            State::Talk => "talk",
        }
    }

    pub fn set_state(&mut self, s: State, now: f64, dur: f64) {
        self.state = s;
        self.state_until = now + dur;
    }

    pub fn show_bubble(&mut self, text: &str, now: f64, dur: f64, tip: bool) {
        self.bubble = Some(Bubble { text: text.into(), until: now + dur, tip });
        if !self.sleeping {
            self.set_state(State::Wave, now, dur.min(4.0));
        }
    }

    pub fn sleep(&mut self) {
        self.sleeping = true;
        self.bubble = None;
    }

    pub fn wake(&mut self, now: f64) {
        self.sleeping = false;
        self.set_state(State::Wave, now, 1.5);
    }

    pub fn start_drag(&mut self, now: f64) {
        self.dragging = true;
        self.sleeping = false;
        self.shake_last_x = self.x;
        self.shake_dir = 0.0;
        self.shake_travel = 0.0;
        self.shake_flips.clear();
        let _ = now;
    }

    /// Chamado a cada movimento durante o arrasto. `min_swing`: px que contam como uma "sacudida".
    /// Retorna true quando acabou de ficar zonzo.
    pub fn drag_to(&mut self, x: f32, lift: f32, now: f64, min_swing: f32) -> bool {
        let dx = x - self.shake_last_x;
        self.x = x;
        self.lift = lift.max(0.0);
        if dx.abs() < 1.0 {
            return false;
        }
        self.shake_last_x = x;
        let dir = dx.signum();
        if dir == self.shake_dir {
            self.shake_travel += dx.abs();
        } else {
            if self.shake_travel >= min_swing {
                self.shake_flips.push(now);
            }
            self.shake_dir = dir;
            self.shake_travel = dx.abs();
        }
        self.shake_flips.retain(|t| now - *t < 1.6);
        if self.shake_flips.len() >= 4 {
            self.shake_flips.clear();
            let was = self.is_dizzy(now);
            self.dizzy_until = now + 5.0;
            return !was;
        }
        false
    }

    pub fn release(&mut self, now: f64) {
        self.dragging = false;
        self.vy = 0.0;
        if self.is_dizzy(now) {
            self.dizzy_until = self.dizzy_until.max(now + 3.5);
        }
    }

    /// `speed`: px físicos/s. `tip_interval`: próximo intervalo sorteado (s). `chat_open` suprime o balão de dica.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        dt: f32,
        now: f64,
        (min_x, max_x): (f32, f32),
        speed: f32,
        gravity: f32,
        chat_open: bool,
        tip_interval: impl FnOnce() -> f64,
    ) {
        // balão
        if let Some(b) = &self.bubble {
            if now > b.until {
                self.bubble = None;
                self.next_tip_at = now + tip_interval();
            }
        } else if now > self.next_tip_at {
            if self.paused || chat_open || self.thinking || self.sleeping || self.dragging {
                self.next_tip_at = now + 20.0;
            } else {
                self.show_bubble(TIP_TEXT, now, 12.0, true);
            }
        }

        if self.dragging {
            return;
        }
        if self.lift > 0.0 {
            self.vy += gravity * dt;
            self.lift -= self.vy * dt;
            if self.lift <= 0.0 {
                self.lift = 0.0;
                self.vy = 0.0;
                self.set_state(State::Idle, now, 1.0);
            }
            return;
        }
        if self.thinking || self.paused || self.sleeping || self.is_dizzy(now) {
            if self.state == State::Walk {
                self.set_state(State::Idle, now, 1.0);
            }
            return;
        }

        match self.state {
            State::Walk => {
                self.x += self.dir * speed * dt;
                if self.x < min_x {
                    self.x = min_x;
                    self.dir = 1.0;
                } else if self.x > max_x {
                    self.x = max_x;
                    self.dir = -1.0;
                }
                if now > self.state_until {
                    self.set_state(State::Idle, now, 2.0 + fastrand::f64() * 4.0);
                }
            }
            State::Idle | State::Wave | State::Talk => {
                if now > self.state_until && self.bubble.is_none() {
                    if fastrand::f32() < 0.35 {
                        self.dir = -self.dir;
                    }
                    self.set_state(State::Walk, now, 4.0 + fastrand::f64() * 8.0);
                }
            }
        }
        self.x = self.x.clamp(min_x, max_x.max(min_x));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Arrasta de um lado para o outro: `swings` idas/voltas de `amp` px, cada uma em `dt_swing` s.
    fn shake(p: &mut Pet, start: f64, swings: usize, amp: f32, dt_swing: f64) -> (bool, f64) {
        let mut t = start;
        let mut became = false;
        for s in 0..swings {
            let dir = if s % 2 == 0 { 1.0 } else { -1.0 };
            for step in 1..=10 {
                t += dt_swing / 10.0;
                let x = 500.0 + dir * amp * step as f32 / 10.0 - if dir < 0.0 { -amp } else { 0.0 };
                became |= p.drag_to(x, 50.0, t, 30.0);
            }
        }
        (became, t)
    }

    #[test]
    fn chacoalhar_rapido_deixa_zonzo() {
        let mut p = Pet::new(500.0, 0.0, 999.0);
        p.start_drag(0.0);
        let (became, t) = shake(&mut p, 0.0, 6, 120.0, 0.15);
        assert!(became);
        assert!(p.is_dizzy(t));
        assert_eq!(p.anim(t), "dizzy");
        p.release(t);
        assert!(p.is_dizzy(t + 3.0), "continua zonzo um tempinho depois de soltar");
        assert!(!p.is_dizzy(t + 6.0), "passa depois de alguns segundos");
    }

    #[test]
    fn arrastar_devagar_nao_deixa_zonzo() {
        let mut p = Pet::new(500.0, 0.0, 999.0);
        p.start_drag(0.0);
        let (became, t) = shake(&mut p, 0.0, 6, 120.0, 1.0); // uma ida/volta por segundo
        assert!(!became);
        assert!(!p.is_dizzy(t));
        assert_eq!(p.anim(t), "held");
    }

    #[test]
    fn mexidinha_pequena_nao_conta() {
        let mut p = Pet::new(500.0, 0.0, 999.0);
        p.start_drag(0.0);
        let (became, _) = shake(&mut p, 0.0, 10, 10.0, 0.1); // tremidinha de 10 px
        assert!(!became);
    }

    #[test]
    fn dormir_e_acordar() {
        let mut p = Pet::new(500.0, 0.0, 999.0);
        p.sleep();
        assert_eq!(p.anim(1.0), "sleep");
        // dormindo não anda nem mostra dica
        let x0 = p.x;
        p.next_tip_at = 0.0;
        for i in 0..100 {
            p.update(0.033, 1.0 + i as f64 * 0.033, (0.0, 2000.0), 100.0, 1000.0, false, || 60.0);
        }
        assert_eq!(p.x, x0);
        assert!(p.bubble.is_none());
        p.wake(5.0);
        assert!(!p.sleeping);
        assert_eq!(p.anim(5.1), "wave");
    }
}
