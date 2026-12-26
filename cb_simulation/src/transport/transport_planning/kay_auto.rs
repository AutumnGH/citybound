//! This is all auto-generated. Do not touch.
#![rustfmt::skip]
#[allow(unused_imports)]
use kay::{ActorSystem, TypedID, RawID, Fate, Actor, TraitIDFrom, ActorOrActorTrait};
#[allow(unused_imports)]
use super::*;



impl Actor for RoadIntent {
    type ID = RoadIntentID;

    fn id(&self) -> Self::ID {
        self.id
    }
    unsafe fn set_id(&mut self, id: RawID) {
        self.id = Self::ID::from_raw(id);
    }
}

#[derive(Serialize, Deserialize)] #[serde(transparent)]
pub struct RoadIntentID {
    _raw_id: RawID
}

impl Copy for RoadIntentID {}
impl Clone for RoadIntentID { fn clone(&self) -> Self { *self } }
impl ::std::fmt::Debug for RoadIntentID {
    fn fmt(&self, f: &mut ::std::fmt::Formatter) -> ::std::fmt::Result {
        write!(f, "RoadIntentID({:?})", self._raw_id)
    }
}
impl ::std::hash::Hash for RoadIntentID {
    fn hash<H: ::std::hash::Hasher>(&self, state: &mut H) {
        self._raw_id.hash(state);
    }
}
impl PartialEq for RoadIntentID {
    fn eq(&self, other: &RoadIntentID) -> bool {
        self._raw_id == other._raw_id
    }
}
impl Eq for RoadIntentID {}

impl TypedID for RoadIntentID {
    type Target = RoadIntent;

    fn from_raw(id: RawID) -> Self {
        RoadIntentID { _raw_id: id }
    }

    fn as_raw(&self) -> RawID {
        self._raw_id
    }
}

impl RoadIntentID {
    
}



impl Into<cb_planning::construction::GestureIntentID> for RoadIntentID {
    fn into(self) -> cb_planning::construction::GestureIntentID {
        cb_planning::construction::GestureIntentID::from_raw(self.as_raw())
    }
}

#[allow(unused_variables)]
#[allow(unused_mut)]
pub fn auto_setup(system: &mut ActorSystem) {
    
    cb_planning::construction::GestureIntentID::register_implementor::<RoadIntent>(system);
}