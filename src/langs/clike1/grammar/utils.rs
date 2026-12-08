use std::fmt::Debug;
use crate::clike1::grammar::{container::WalkGroupContainer, TokensTrait};

// pub fn groups_debug_print<'g, GR, TS>(root:WalkGroupContainer<'g, GR, TS>)
// where
//     TS:Clone+Iterator,
//     GR:Clone+Debug,
//     <TS as Iterator>::Item: Debug,
// {


//     let mut stk=vec![(root,0)];

//     while let Some((cur,depth))=stk.pop() {
//         let indent="    ".repeat(depth);
//         // let xx= cur.tokens().map(|x|format!("{x:?}")).collect::<Vec<_>>().join(", ");
//         // println!("{indent}group: {:?} : [{}]",cur.name2(),xx);
//         if let Some(name)=cur.name2() {
//             // let xx= cur.tokens().map(|x|format!("{x:?}")).collect::<Vec<_>>().join(", ");
//             println!("{indent}group: {name:?}",);
//             stk.extend(cur.children().rev().map(|c|(c,depth+1)));

//             if cur.children().len()==0 {
//                 for t in cur.tokens() {
//                     println!("{indent}    {t:?}");
//                 }
//             }
//         } else  {
//             for t in cur.tokens() {
//                 println!("{indent}{t:?}");
//             }

//         }
//     }
// }


pub fn groups_debug_print<'g, GR, TS>(root:WalkGroupContainer<'g, GR, TS>,betweens:bool,)
where
    TS:Clone+TokensTrait+Iterator, //+Debug,
    GR:Clone+Debug,
    <TS as Iterator>::Item: Debug,
{
    enum Thing<'g,GR,TS,>
    where
        TS:Clone,
        // T:Debug,
    {
        Tokens(TS),
        // Token(T),
        Group(WalkGroupContainer<'g,GR,TS>),
        // Between(TS),
    }

    let mut stk = vec![(Thing::Group(root),0)];

    while let Some((cur,depth))=stk.pop() {
        let indent="    ".repeat(depth);

        match cur {
            Thing::Group(cur) => {
                let b=betweens || cur.name2().is_some() || depth==0;

                // let b = (!betweens || cur.name2().is_some())
                if b {

                    println!("{indent}group: {}",
                        cur.name2().map(|x|format!("{x:?}")).unwrap_or_else(||"_".to_string()),
                    );
                }

                let depth2=depth+b.then_some(1).unwrap_or(0);

                if cur.child_num()==0 {
                    stk.push((Thing::Tokens(cur.tokens()),depth2));

                    if cur.tokens().len2()==0 {
                        println!("gempty:{:?}",cur.name2());
                    }
                } else {
                    for child_group in cur.children_ext(true).rev() {
                        // if child_group.name2().is_none() && depth!=0 {
                        //     stk.push((Thing::Between(child_group.tokens()),depth+1));

                        // } else {
                            stk.push((Thing::Group(child_group),depth2));

                        // }
                    }

                    // for child_ind in (0..cur.child_num()+1).rev() {
                    //     if let Some(child_group)=cur.child(child_ind) {
                    //         stk.push((Thing::Group(child_group),depth+1));
                    //     }

                    //     if let Some(tokens) = cur.between_tokens(child_ind) {
                    //         // println!("==={:?}",tokens.len2());
                    //         stk.push((Thing::Between(tokens),depth+1));
                    //     }
                    // }
                }


                // let mut cur_tokens = cur.tokens();

                // for (child_ind,child_group) in cur.children().enumerate().rev() {
                //     let child_tokens=child_group.tokens();
                //     let ps_len=cur_tokens.inds2().end-child_tokens.inds2().end;
                //     // let ps=cur_tokens.take_end2(ps_len).unwrap();

                //     // let mut ps=cur_tokens.clone();
                //     // ps.eat2(cur_tokens.len2()-ps_len);

                //     let ps={
                //         let x=cur_tokens.take2(cur_tokens.len2()-ps_len).unwrap();
                //         let ps=cur_tokens;
                //         cur_tokens=x;
                //         ps
                //     };

                //     // // let ps = cur_tokens.clone().take_start2(cur_tokens.len2()-ps_len).unwrap();

                //     // stk.extend(ps.map(|t|(Thing::Token(t),depth+1)).rev());

                //     {
                //         let stk_len=stk.len();
                //         stk.extend(ps.map(|t|(Thing::Token(t),depth+1)));
                //         stk[stk_len ..].reverse();
                //     }

                //     stk.push((Thing::Group(child_group),depth+1));

                //     // cur_tokens.take_end2(child_tokens.len2()).unwrap();
                //     cur_tokens=cur_tokens.clone().take2(cur_tokens.len2()-child_tokens.len2()).unwrap();

                // }

                // //
                // // stk.extend(cur_tokens.map(|t|(Thing::Token(t),depth+1)).rev());
                // {
                //     let stk_len=stk.len();
                //     stk.extend(cur_tokens.map(|t|(Thing::Token(t),depth+1)));
                //     stk[stk_len ..].reverse();
                // }

            }
            // Thing::Between(tokens) => {
            //     if betweens {
            //         println!("{indent}between",);
            //         stk.push((Thing::Tokens(tokens),depth+1));
            //     } else {
            //         stk.push((Thing::Tokens(tokens),depth));
            //     }
            // }
            Thing::Tokens(tokens) => {

                    // println!("{indent}{tokens:?} : {}",tokens.len2());
                for t in tokens {
                    println!("{indent}{t:?}");
                }
            }
        }
    }
}