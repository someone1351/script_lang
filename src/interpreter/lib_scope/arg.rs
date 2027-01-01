use crate::Value;


#[derive(Debug,Clone,Copy,Hash,PartialEq,Eq)]
pub enum Arg {
    Bool,
    Float,
    Int,
    String,

    Nil,
    // Func,

    Custom(std::any::TypeId),
    // CustomMut(std::any::TypeId),
    CustomRef(std::any::TypeId),
    CustomMutRef(std::any::TypeId),

    // CustomAny,
    // CustomAnyMut,
    // CustomAnyRef,
    // CustomAnyMutRef,

    Any,
    AnyRef,
}

impl Arg {
    pub fn custom<T:'static>() -> Arg {
        Arg::Custom(std::any::TypeId::of::<T>())
    }
    pub fn custom_ref<T:'static>() -> Arg {
        Arg::CustomRef(std::any::TypeId::of::<T>())
    }
    // pub fn custom_mut<T:'static>() -> Arg {
    //     Arg::CustomMut(std::any::TypeId::of::<T>())
    // }
    pub fn custom_mut<T:'static>() -> Arg {
        Arg::CustomMutRef(std::any::TypeId::of::<T>())
    }

    pub fn from_value(value:&Value) -> Option<Arg> {
        match value {
            Value::Bool(_) => Some(Arg::Bool),
            Value::Int(_) => Some(Arg::Int),
            Value::Float(_) => Some(Arg::Float),
            Value::String(_) => Some(Arg::String),
            Value::Custom(_) => None, //Some(Arg::Custom(c.type_info().id())), //why is this none? because don't know if it should be arg custom or customref, maybe default to custom?
            Value::Nil => Some(Arg::Nil),
            Value::Void => None,
            Value::Undefined => None,
        }
    }
    pub fn from_custom_value(value:&Value) -> Option<Arg> {
        if let Value::Custom(c)=value {
            // Some(Arg::Custom(c.type_id()))
            Some(Arg::Custom(c.type_info().id()))
        } else {
            None
        }
    }

    pub fn from_custom_value_ref(value:&Value) -> Option<Arg> {
        if let Value::Custom(c)=value {
            // Some(Arg::CustomRef(c.type_id()))
            Some(Arg::CustomRef(c.type_info().id()))
        } else {
            None
        }
    }

    // pub fn from_custom_value_mut(value:&Value) -> Option<Arg> {
    //     value.get_custom().and_then(|c|c.is_mut().then(||Arg::CustomMut(c.type_info().id())))
    // }
    pub fn from_custom_value_mut_ref(value:&Value) -> Option<Arg> {
        value.get_custom().and_then(|c|c.is_mut().then(||Arg::CustomMutRef(c.type_info().id())))
    }

    pub fn is_value(&self,value:&Value) -> bool {
        match (value,self) {
            (Value::Bool(_),Arg::Bool) => true,
            (Value::Int(_),Arg::Int) => true,
            (Value::Float(_),Arg::Float) => true,
            (Value::String(_),Arg::String) => true,

            // (Value::Custom(c),Arg::Func) => c.type_id()==std::any::TypeId::of::<Closure>(),

            (Value::Custom(c),Arg::Custom(t)) => c.type_info().id()==*t,
            (Value::Custom(c),Arg::CustomRef(t)) => c.type_info().id()==*t,

            // (Value::Custom(_),Arg::CustomAny) => true,
            // (Value::Custom(_),Arg::CustomAnyRef) => true,

            // (Value::Custom(c),Arg::CustomMut(t)) => c.is_mut() && c.type_info().id()==*t,
            (Value::Custom(c),Arg::CustomMutRef(t)) => c.is_mut() && c.type_info().id()==*t,

            // (Value::Custom(c),Arg::CustomAnyMut) => c.is_mut(),
            // (Value::Custom(c),Arg::CustomAnyMutRef) => c.is_mut(),

            (_,Arg::AnyRef) => true,
            (_,Arg::Any) => true,

            _ => false,
        }
    }

    pub fn is_custom_not_ref(&self) -> bool {
        match self {
            Arg::Custom(_)
            // |Arg::CustomAny
            // | Arg::CustomMut(_)
            // |Arg::CustomAnyMut
            |Arg::Any
            => true,
            _ => false
        }
    }
    pub fn is_custom_ref(&self) -> bool {
        match self {
            Arg::CustomRef(_)
            // |Arg::CustomAnyRef
            |Arg::CustomMutRef(_)
            // |Arg::CustomAnyMutRef
            |Arg::AnyRef
            => true,
            _ => false
        }
    }
}
