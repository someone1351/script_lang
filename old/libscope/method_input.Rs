

// #[derive(Clone, Copy)]
// pub enum MethodInputType<'m> {
//     Method{name:&'m str},
//     FieldNamed{name:&'m str},
//     Field{no_symbols:bool},
// }
// #[derive(Clone, Hash,Eq,PartialEq )]
// pub enum MethodInputType2 {
//     Method{name:String},
//     FieldNamed{name:String},
//     Field{no_symbols:bool},
// }
// impl Into<MethodInputType2> for  MethodInputType<'_> {
//     fn into(self) -> MethodInputType2 {
//         match self {
//             MethodInputType::Method { name } => MethodInputType2::Method { name: name.to_string() },
//             MethodInputType::FieldNamed { name } => MethodInputType2::FieldNamed { name: name.to_string() },
//             MethodInputType::Field { no_symbols: allow_symbols } => MethodInputType2::Field { no_symbols: allow_symbols },
//         }
//     }
// }
// impl<'m> Into<MethodInputType<'m>> for MethodInputType2 {
//     fn into(self) -> MethodInputType<'m> {
//         match self {
//             MethodInputType2::Method { name } => MethodInputType::Method { name: name.as_str() },
//             MethodInputType2::FieldNamed { name } => MethodInputType::FieldNamed { name: name.as_str() },
//             MethodInputType2::Field { allow_symbols } => MethodInputType::Field { allow_symbols:allow_symbols },
//         }
//     }
// }

// impl<'m> MethodInputType2 {
//     fn my_to_ref(&'m self) -> MethodInputType<'m> {
//         match self {
//             MethodInputType2::Method { name } => MethodInputType::Method { name: name.as_str() },
//             MethodInputType2::FieldNamed { name } => MethodInputType::FieldNamed { name: name.as_str() },
//             MethodInputType2::Field { allow_symbols } => MethodInputType::Field { allow_symbols:*allow_symbols },
//         }
//     }
// }
// impl<'m> std::borrow::Borrow<MethodInputType<'m>> for MethodInputType2 {
//     fn borrow(& self) -> &'m MethodInputType<'m> {
//        &self.my_to_ref()
//     }
// }
