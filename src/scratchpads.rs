use penrose::x::{Atom, Prop, Query, XConn};
use penrose::{Result, Xid};

/// Windows with this text as either half of WM_CLASS. Penrose's `ClassName`
/// only looks at the class, but `xterm -name` sets the instance, and changing
/// xterm's class would lose the user's `XTerm*` resources.
pub struct ClassOrInstance(pub String);

impl<X: XConn> Query<X> for ClassOrInstance {
    fn run(&self, id: Xid, x: &X) -> Result<bool> {
        Ok(matches!(
            x.get_prop(id, Atom::WmClass.as_ref())?,
            Some(Prop::UTF8String(strs)) if strs.contains(&self.0)
        ))
    }
}
