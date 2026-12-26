//! This is all auto-generated. Do not touch.
#![rustfmt::skip]
#[allow(unused_imports)]
use kay::{ActorSystem, TypedID, RawID, Fate, Actor, TraitIDFrom, ActorOrActorTrait};
#[allow(unused_imports)]
use super::*;



impl Actor for ZoneIntent {
    type ID = ZoneIntentID;

    fn id(&self) -> Self::ID {
        self.id
    }
    unsafe fn set_id(&mut self, id: RawID) {
        self.id = Self::ID::from_raw(id);
    }
}

#[derive(Serialize, Deserialize)] #[serde(transparent)]
pub struct ZoneIntentID {
    _raw_id: RawID
}

impl Copy for ZoneIntentID {}
impl Clone for ZoneIntentID { fn clone(&self) -> Self { *self } }
impl ::std::fmt::Debug for ZoneIntentID {
    fn fmt(&self, f: &mut ::std::fmt::Formatter) -> ::std::fmt::Result {
        write!(f, "ZoneIntentID({:?})", self._raw_id)
    }
}
impl ::std::hash::Hash for ZoneIntentID {
    fn hash<H: ::std::hash::Hasher>(&self, state: &mut H) {
        self._raw_id.hash(state);
    }
}
impl PartialEq for ZoneIntentID {
    fn eq(&self, other: &ZoneIntentID) -> bool {
        self._raw_id == other._raw_id
    }
}
impl Eq for ZoneIntentID {}

impl TypedID for ZoneIntentID {
    type Target = ZoneIntent;

    fn from_raw(id: RawID) -> Self {
        ZoneIntentID { _raw_id: id }
    }

    fn as_raw(&self) -> RawID {
        self._raw_id
    }
}

impl ZoneIntentID {
    
}



impl Into<cb_planning::construction::GestureIntentID> for ZoneIntentID {
    fn into(self) -> cb_planning::construction::GestureIntentID {
        cb_planning::construction::GestureIntentID::from_raw(self.as_raw())
    }
}


impl LandUseID {
    
}



impl Into<std::fmt::DisplayID> for LandUseID {
    fn into(self) -> std::fmt::DisplayID {
        std::fmt::DisplayID::from_raw(self.as_raw())
    }
}

#[allow(unused_variables)]
#[allow(unused_mut)]
pub fn auto_setup(system: &mut ActorSystem) {
    
    cb_planning::construction::GestureIntentID::register_implementor::<ZoneIntent>(system);
    
    std::fmt::DisplayID::register_implementor::<LandUse>(system);
}