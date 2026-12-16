// ABOUTME: Keep the selected device connection under cancellation while joining a terminal.
// ABOUTME: Give the worker the live guard so it can detach before closing both channels.
use super::*;
use crate::control::{Pin, Terminal};

#[cfg(test)]
mod tests;

impl Connection {
    pub fn attach(
        self,
        expected: &Pin,
        session: &str,
        block: &str,
        selection: Weak<()>,
    ) -> Result<(Terminal, ssh::Guard)> {
        if Pin::decode(&self.pin)? != *expected {
            return Err(Error::Identity);
        }
        let terminal = Terminal::attach_shared(
            self.observer,
            self.screens,
            &self.pin,
            session,
            block,
            selection,
        )?;
        self.guard.activate()?;
        Ok((terminal, self.guard))
    }
}
