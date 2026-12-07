mod arg;
mod arg_node;

#[derive(Clone)]
pub struct LibScope<X> { //
    methods : HashMap<String,usize>, //node_ind
    // methods : HashMap<MethodInputType2,usize>, //node_ind
    nodes : Vec<ArgNode<X>>,


}

    fn get_insert_root_node_ind(&mut self,
        n:&str
        // input_type:MethodInputType<'_>,
    ) -> usize {
        *self.methods.entry(
            n.to_string()
            // input_type.into()
        ).or_insert_with(||{
            let ind=self.nodes.len();
            self.nodes.push(Default::default());
            ind
        })
    }

    fn get_insert_child_node_ind(&mut self, node_ind:usize, value_type : Arg) -> usize {
        if let Some(&child_node_ind)=self.get_node(node_ind).children.get(&value_type) {
            child_node_ind
        } else {
            let child_node_ind=self.nodes.len();
            self.get_node_mut(node_ind).children.insert(value_type, child_node_ind);
            self.nodes.push(Default::default());
            child_node_ind
        }
    }

    fn get_root_node_ind(&self,
        n:&str
        // input_type:&MethodInputType2
    ) -> Option<usize> {
        self.methods.get(n).cloned()
    }

    fn get_node(&self,node_ind:usize) -> &ArgNode<X> {
        self.nodes.get(node_ind).unwrap()
    }

    fn get_node_mut(&mut self,node_ind:usize) -> &mut ArgNode<X> {
        self.nodes.get_mut(node_ind).unwrap()
    }

    fn get_child_node_ind(&self, node_ind:usize, value_type : Arg) -> Option<usize> {
        self.get_node(node_ind).children.get(&value_type).cloned()
    }



    //////////////////

    // pub fn field_named<'m>(&'m mut self,name : &'m str,
    //     func: impl Fn(FuncContext<X>)->Result<Value,MachineError>+'static+Send+Sync
    // ) -> MethodInput<'m,X> {
    //     MethodInput {
    //         lib_scope: self,
    //         // name,
    //         input_type:MethodInputType::FieldNamed { name, },
    //         method_type:MethodType::NonMut(Arc::new(func)),
    //         args: Vec::new(),
    //         optional_start: None,
    //         // variadic: false,
    //     }
    // }
    // pub fn field_no_symbols<'m>(&'m mut self,
    //     func: impl Fn(FuncContext<X>)->Result<Value,MachineError>+'static+Send+Sync
    // ) -> MethodInput<'m,X> {
    //     MethodInput {
    //         lib_scope: self,
    //         // name,
    //         input_type:MethodInputType::Field { no_symbols:true, } ,
    //         method_type:MethodType::NonMut(Arc::new(func)),
    //         args: Vec::new(),
    //         optional_start: None,
    //         // variadic: false,
    //     }
    // }
    // pub fn field<'m>(&'m mut self, //no_symbols:bool,
    //     func: impl Fn(FuncContext<X>)->Result<Value,MachineError>+'static+Send+Sync
    // ) -> MethodInput<'m,X> {
    //     MethodInput {
    //         lib_scope: self,
    //         // name,
    //         input_type:MethodInputType::Field { no_symbols:false, } ,
    //         method_type:MethodType::NonMut(Arc::new(func)),
    //         args: Vec::new(),
    //         optional_start: None,
    //         // variadic: false,
    //     }
    // }
    // pub fn field<'m>(&'m mut self, //no_symbols:bool,
    //     func: impl Fn(FuncContext<X>)->Result<Value,MachineError>+'static+Send+Sync
    // ) -> MethodInput<'m,X> {
    //     self.method("field", func)
    // }

    // pub fn method<'m>(&'m mut self,name : &'m str,
    //     func: impl Fn(FuncContext<X>)->Result<Value,MachineError>+'static+Send+Sync
    // ) -> MethodInput<'m,X> {
    //     MethodInput {
    //         lib_scope: self,
    //         // name,
    //         input_type:MethodInputType::Method { name, },
    //         method_type:MethodType::NonMut(Arc::new(func)),
    //         args: Vec::new(),
    //         optional_start: None,
    //         // variadic: false,
    //     }
    // }

/*
current:
    lib_scope.method("method",|context|Ok(Value::Nil))
        .any().end()

idea 1:
    lib_scope
        .method("parent").custom_ref::<Entity>().end()
        .getter(Some("parent")).custom_ref::<Entity>().end()
        .submit(|context|{
            Ok(Value::Nil)
        });

    lib_scope
        .setter(Some("parent")).custom_ref::<Entity>().custom_ref::<Entity>().end()
        .submit(|context|{
            Ok(Value::Nil)
        });

idea2:
    let parent_bind=lib_scope.binding(|context|{
        Ok(Value::Nil)
    });

    parent_bind.method("parent").custom_ref::<Entity>().end();
    parent_bind.getter(Some("parent")).custom_ref::<Entity>().end();

    let set_parent_bind=lib_scope.binding(|context|{
        Ok(Value::Nil)
    });
    set_parent_bind.custom_ref::<Entity>().custom_ref::<Entity>().end()

*/


// impl<'b,'a:'b,X> LibScope<'a,X> {
//     pub fn make_copy(&self) -> LibScope<'b,X> {
//         let mut nodes: Vec<ArgNode<'b,X>> = Vec::new();

//         for node in self.nodes.iter() {
//             let func=match &node.func {
//                 Some(MethodType::NonMut(x)) => Some(MethodType::NonMut(x.clone())),
//                 Some(MethodType::Mut(x)) => Some(MethodType::Mut(x.clone())),
//                 None => None
//             };

//             nodes.push(ArgNode { variadic: node.variadic, children: node.children.clone(), func });
//         }

//         LibScope {
//             constants : self.constants.clone(),
//             methods : self.methods.clone(),
//             nodes,
//         }
//     }
// }


    // pub fn get_method_field_named<'x,I>(&self,
    //     n : &str,
    //     params : I,
    //     // var_scope : &VarScope,
    // ) -> Option<Method<X>>
    // where
    //     I: IntoIterator<Item=&'x Value>
    // {
    //     self.inner_get_method(&MethodInputType2::FieldNamed{ name: n.to_string() }, params)
    // }

    // pub fn get_method_field<'x,I>(&self,
    //     no_symbols:bool,
    //     params : I,
    //     // var_scope : &VarScope,
    // ) -> Option<Method<X>>
    // where
    //     I: IntoIterator<Item=&'x Value>
    // {
    //     self.inner_get_method(&MethodInputType2::Field { no_symbols }, params)
    // }




    fn inner_get_method<'x,I>(&self,
        n : &str,
        // input_type:&MethodInputType2,
        params : I) -> Option<Method<X>>
    where
        I: IntoIterator<Item=&'x Value>,
    {
        // println!("methods {:?}",self.methods);
        // println!("nodes {:?}",self.nodes);

        let params = params.into_iter().collect::<Vec<_>>();

        let Some(root_node_ind)=self.get_root_node_ind(n) else {
            return None;
        };

        //
        if params.len()==0 {
            let root_node=self.get_node(root_node_ind);
            let func=root_node.func.clone();

            return func.and_then(|func|Some(Method{
                method_type:func,
                args_path:Vec::new(),
            }));
        }

        //
        let mut best_score : usize = 0;
        let mut best_func : Option<MethodType<X>> = None;
        let mut best_path : Vec<Arg> = Vec::new();

        //
        let mut stk: Vec<(usize, usize, usize,Vec<Arg>)>=vec![(0,root_node_ind,0,Vec::new())]; //(param_ind,node_ind,score,path)

        while let Some((param_ind,node_ind,score,path))=stk.pop() {
            let is_end=param_ind+1==params.len();
            let param=*params.get(param_ind).unwrap();
            // let node=self.get_node(node_ind);

            //
            let mut todos=Vec::new(); //param_type,node_ind,score

            //make list of children of cur node to traverse
            if param.is_custom_any() {
                // for arg_type in [
                //     Arg::from_custom_value(param),
                //     Arg::from_custom_value_ref(param),
                //     Arg::from_custom_value_mut(param),
                //     Arg::from_custom_value_mut_ref(param),
                // ] {
                //     let arg_type=arg_type.unwrap();

                //     if let Some(child_node_ind)=self.get_child_node_ind(node_ind, arg_type) {
                //         // let child_node=self.get_node(child_node_ind);
                //         todos.push((arg_type,child_node_ind,score+6)); //specific types have highest score
                //     }
                // }

                for arg_type in [Arg::from_custom_value(param),Arg::from_custom_value_ref(param),] {
                    let arg_type=arg_type.unwrap();

                    if let Some(child_node_ind)=self.get_child_node_ind(node_ind, arg_type) {
                        todos.push((arg_type,child_node_ind,score+6)); //specific types have highest score
                    }
                }

                if param.is_mut() {
                    for arg_type in [
                        // Arg::from_custom_value_mut(param),
                        Arg::from_custom_value_mut_ref(param),] {
                        let arg_type=arg_type.unwrap();

                        if let Some(child_node_ind)=self.get_child_node_ind(node_ind, arg_type) {
                            todos.push((arg_type,child_node_ind,score+6)); //specific types have highest score
                        }
                    }
                }
            } else if let Some(arg_type)=Arg::from_value(param) {
                if let Some(child_node_ind)=self.get_child_node_ind(node_ind, arg_type) {
                    // let child_node=self.get_node(child_node_ind);
                    todos.push((arg_type,child_node_ind,score+6)); //specific types have highest score
                }
            }

            // if param.is_custom_any() {
            //     if let Some(child_node_ind)=self.get_child_node_ind(node_ind, Arg::CustomAny) {
            //         todos.push((Arg::CustomAny,child_node_ind,score+4)); //general custom lessor score
            //     }

            //     if let Some(child_node_ind)=self.get_child_node_ind(node_ind, Arg::CustomAnyRef) {
            //         todos.push((Arg::CustomAnyRef,child_node_ind,score+4)); //general custom lessor score
            //     }

            //     if param.is_mut() {
            //         if let Some(child_node_ind)=self.get_child_node_ind(node_ind, Arg::CustomAnyMut) {
            //             todos.push((Arg::CustomAnyMut,child_node_ind,score+4)); //general custom lessor score
            //         }


            //         if let Some(child_node_ind)=self.get_child_node_ind(node_ind, Arg::CustomAnyMutRef) {
            //             todos.push((Arg::CustomAnyMutRef,child_node_ind,score+4)); //general custom lessor score
            //         }
            //     }
            // }

            if let Some(child_node_ind)=self.get_child_node_ind(node_ind, Arg::Any) {
                todos.push((Arg::Any,child_node_ind,score+2)); //and dynamic the smallest score
            }

            //
            for (arg_type,child_node_ind,child_score) in todos {
                let child_node=self.get_node(child_node_ind);

                let mut path=path.clone();
                path.push(arg_type);

                if is_end {
                    if let Some(child_func)=&child_node.func {
                        if child_score>best_score {

                            best_score=child_score;
                            best_func=Some(child_func.clone());
                            best_path=path;
                        }
                    }
                } else {
                    if child_node.variadic {
                        let mut inner_child_score_sum = child_score;
                        let mut ok=true;

                        for inner_param_ind in param_ind+1 .. params.len() {
                            let inner_param=*params.get(inner_param_ind).unwrap();

                            // if !inner_param.is_type(arg_type)
                            if !arg_type.is_value(inner_param)
                            {
                                ok=false;
                                break;
                            }

                            inner_child_score_sum+=child_score-1; //variadic methods have lesser score to nonvariadic
                        }

                        if ok {
                            if inner_child_score_sum>best_score {
                                best_score=inner_child_score_sum;
                                best_func=Some(child_node.func.clone().unwrap());
                                best_path=path.clone();
                            }
                        }
                    }

                    //also add it to the stk, incase it has any children that can be used
                    stk.push((param_ind+1,child_node_ind,child_score,path));
                }
            }

        }

        return best_func.and_then(|func|Some(Method{
            method_type:func,
            args_path:best_path,
        }));
    }
	
	

    fn inner_insert_method<T>(&mut self,
        name:&str,
        // input_type:MethodInputType<'_>,
        args : T,optional_start : Option<usize>,variadic:bool,func:MethodType<X>)
    where
        T:AsRef<[Arg]>
    {
        let args=args.as_ref().to_vec();

 

        //
        let root_node_ind=self.get_insert_root_node_ind(name);

        //no params
        if args.len()==0 || optional_start==Some(0) {
            let root_node=self.nodes.get_mut(root_node_ind).unwrap();
            root_node.func=Some(func.clone());
        }

        //
        let mut cur_node_ind=root_node_ind;

        for (arg_ind,&arg) in args.iter().enumerate() {
            let child_node_ind=self.get_insert_child_node_ind(cur_node_ind, arg);
            let child_node=self.get_node_mut(child_node_ind);

            //
            let is_next_optional=optional_start.is_some_and(|optional_start|arg_ind+1>=optional_start);
            let is_end = arg_ind+1==args.len();
            let is_variadic = is_end && variadic;

            child_node.variadic=is_variadic;

            if is_end || is_next_optional {
                child_node.func=Some(func.clone());
            }

            cur_node_ind=child_node_ind;
        }
    }