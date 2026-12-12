//! Who acts, and what they may do.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActorKind {
    Person,
    System,
}

impl ActorKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Person => "person",
            Self::System => "system",
        }
    }
}

/// The author of a change, as the revisions and the journal record it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Actor {
    kind: ActorKind,
    id: String,
}

impl Actor {
    pub fn kind(&self) -> ActorKind {
        self.kind
    }

    pub fn id(&self) -> &str {
        &self.id
    }
}

/// An actor that is a person, for what neither the system nor an agent may do.
#[derive(Clone, Debug)]
pub struct PersonActor(Actor);

impl PersonActor {
    /// The one implicit person, as long as Pointsman has no login.
    pub fn local() -> Self {
        Self(Actor {
            kind: ActorKind::Person,
            id: "local".to_owned(),
        })
    }
}

/// Who may change the configuration: a person, or the repair command.
#[derive(Clone, Debug)]
pub struct ConfigActor(Actor);

impl ConfigActor {
    pub fn cli() -> Self {
        Self(Actor {
            kind: ActorKind::System,
            id: "cli".to_owned(),
        })
    }

    pub fn actor(&self) -> &Actor {
        &self.0
    }
}

impl From<PersonActor> for ConfigActor {
    fn from(person: PersonActor) -> Self {
        Self(person.0)
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Action {
    Configure,
}

#[derive(Clone, Copy, Debug)]
pub enum Scope {
    Install,
}

/// The one access check. It allows everything until users exist.
pub fn may(_actor: &ConfigActor, action: Action, scope: Scope) -> bool {
    match (action, scope) {
        (Action::Configure, Scope::Install) => true,
    }
}
