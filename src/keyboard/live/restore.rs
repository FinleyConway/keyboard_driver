use crate::CommError;
use crate::Keyboard;
use crate::LightSpec;

pub struct RestoreOnDrop<'a> {
    pub keyboard: &'a Keyboard,
    pub spec: &'a LightSpec,
    pub armed: bool,
}

impl RestoreOnDrop<'_> {
    pub fn finish(mut self) -> Result<(), CommError> {
        self.armed = false;

        return self.keyboard.set_lighting(self.spec);
    }
}

impl Drop for RestoreOnDrop<'_> {
    fn drop(&mut self) {
        if self.armed {
            let _ = self.keyboard.set_lighting(self.spec);
        }
    }
}
