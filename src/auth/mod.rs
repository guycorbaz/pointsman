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
    /// The task that takes files from the inputs.
    pub fn intake() -> Self {
        Self::system("intake")
    }

    /// The task that writes the nightly snapshot.
    pub fn jobs() -> Self {
        Self::system("jobs")
    }

    /// The task that looks at the copies to be taken and at the running routing.
    pub fn watch() -> Self {
        Self::system("watch")
    }

    /// The task that sends the emails.
    pub fn alerts() -> Self {
        Self::system("alerts")
    }

    /// What Pointsman does before it serves anything.
    pub fn startup() -> Self {
        Self::system("startup")
    }

    fn system(id: &str) -> Self {
        Self {
            kind: ActorKind::System,
            id: id.to_owned(),
        }
    }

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

    pub fn actor(&self) -> &Actor {
        &self.0
    }
}

/// Who may change the configuration: a person, or the repair command.
#[derive(Clone, Debug)]
pub struct ConfigActor(Actor);

impl ConfigActor {
    pub fn cli() -> Self {
        Self(Actor::system("cli"))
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
    /// See the documents of a queue, and how many there are.
    View,
    /// Claim and skip the documents of a queue.
    Triage,
    /// Choose an entry for a document.
    Route,
    /// Take a document out of a queue to put it in another one, or put it there. Only a person
    /// may.
    Move,
    /// Route a document that is held. Only a person may.
    ConfirmHold,
    /// Have a delivered copy removed. Only a person may.
    RemoveCopy,
    /// Take a completed routing back. Only a person may.
    Undo,
    /// Discard a waiting document, or return a discarded one. Only a person may.
    Discard,
    /// Say how an incident about a copy was settled. Only a person may.
    SettleIncident,
}

#[derive(Clone, Copy, Debug)]
pub enum Scope<'a> {
    Install,
    /// The queue of this id.
    Queue(#[expect(dead_code, reason = "read once users have rights")] &'a str),
}

/// The one access check. It allows everything until users exist.
pub fn may(actor: &Actor, action: Action, scope: Scope) -> bool {
    let is_person = actor.kind() == ActorKind::Person;
    match (action, scope) {
        (Action::Configure, Scope::Install) => true,
        (Action::View | Action::Triage | Action::Route, Scope::Queue(_)) => true,
        (
            Action::Move
            | Action::ConfirmHold
            | Action::RemoveCopy
            | Action::Undo
            | Action::Discard
            | Action::SettleIncident,
            Scope::Queue(_),
        ) => is_person,
        (Action::Configure, Scope::Queue(_)) | (_, Scope::Install) => false,
    }
}
