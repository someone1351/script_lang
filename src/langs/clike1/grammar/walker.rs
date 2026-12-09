
/*

for err loc, should use end_loc of last token

TODO
* record only last fail, instead of all of them?

NOTE
* problem with expects, if have or(and(A,B), Eol)
    if A succeeds, but B fails, so have B in expects
    but for input there is an Eol before A, then the
    Eol in the OR will succeed, clearing the B from expects

    currently the solution is to do  or(and(A,or(B, Error)), Eol)
    so that it will stop if A succeeds, but B fails

    slight issues if or(and(A,B), and(A,C), Eol)
        and if you wanted it to report B or C expected
        could do
            X => and(A, or(B,C,Error))
        then
            or(
                groupB(and(X hadB)),
                groupC(and(X hadC)),
            )

NOTE
* need to point to errors at end of token, at token or maybe before?
** like if expecting semicolon, should point to end of token it ws epxected after
** if unknown token eg no expects, then should point at

NOTE
* a parse might actually end up on a success, but fail to parse all the input
** due to things in the grammar being optional

TODO
* make skipped eol's not be included in start of a group?
** so then don't need filtered_token_iter


TODO
* replace non terms with generic, so can use enums for them
** could have NonTerms{Start,NonTerm(NT)}
*** so can declare enum hidden inside of rules func

* also allow group name to be a generic, ie enum
** or a func to handle putting it in an enum or whatever

TODO
* on grammar_primitive bein run
** if the primitive wasn't trimmable, and tokens needed to be trimmed
*** need to some how when ending the group, to trim the group;s token
**** maybe set a flag in work, and on success, pass it on

TODO
* have option to add groups for tokens that are inbetween sibinling groups

TODO
* check if "start" nonterm is stored in stow_news, and disallow that if it is

WANTED TO
* allow multiple wases instead of just storing a single one, but couldn't think how to know how

TODO
* test NOT
* save what NOT parses
** when saving it's groups in self.groups2, and on success,
*** need to temporarily pop the NOTs groups and
*** and then move self.group_news2 to self.groups2,
*** before adding the NOTs groups back
*/

use super::error::*;
use super::temp_data::*;
use core::panic;


use crate::clike1::grammar::PrimitiveTrait;
use crate::clike1::grammar::TokensPrimitiveTrait;
// use crate::clike::grammar::TokensGetTrait;
use crate::clike1::grammar::TokensTrait;
// use crate::clike::tokenizer::TokenContainer;
use super::super::grammar::data::{Walk,WalkGroup};
// use super::super::tokenizer::{TokenIterContainer, ValueContainer};

use super::node::*;
use std::fmt::Debug;

// use data::*;
// use error::*;


pub struct GrammarWalker<'g,NT,P,GR,TS,GF>
where
    P:Clone, //+core::hash::Hash+PartialEq+Eq,
    TS:Clone,
    GR:Clone,
    // G: Fn(&str)->Option<&GrammarNode<'g,NT,P,GR>>,
{
    // non_term_cache:HashMap<NT, &'g GrammarNode<'g,NT,P,GR>>,

    work_error_len:usize, //what is this?

    top_tokens:TS,
    tokens_remaining: TS,
    tokens_furthest: TS,
    expect_token_start2: TS,

    grammar_func:GF,
    stk: Vec<Work<'g,NT,P,GR,TS>>,
    step_count:usize,


    expect_news2:Vec<TempExpectNew2<'g,TS>>,
    expects2:Vec<TempExpect2<'g,TS>>,
    expects_temp2:Vec<TempExpect2<'g,TS>>,

    debug:bool,

    // groups:Vec<TempGroup<GR,TS>>,

    group_news2:Vec<TempGroupNew2<GR,TS>>,
    groups2:Vec<TempGroup2<GR,TS>>,

    stow_news:Vec<TempStowNew<NT,TS>>,
    stows:Vec<TempStow<'g,NT,P,GR,TS>>,
    // stow_groups1:Vec<TempGroup<GR,TS>>,

    was_news:Vec<TempWas<'g,NT,P,GR>>,
    wases:Vec<TempWas<'g,NT,P,GR>>,

    stow_disable:bool,
}

impl<'g,NT,P,GR,TS,GF> GrammarWalker<'g,NT,P,GR,TS,GF>
where
    NT:core::hash::Hash+Clone+Eq+PartialEq+Debug,
    P:Clone+Debug+PrimitiveTrait+Eq+PartialEq,
    GR:Debug+PartialEq+Eq+Clone,
    TS: Clone+TokensTrait+TokensPrimitiveTrait<P>+Debug ,
    GF: Fn(NT)->Option<&'g GrammarNode<'g,NT,P,GR>>,
{

    pub fn new(top_primitives:TS, grammar_func:GF,) -> Self {
        const INITIAL_CAP: usize = 5000;

        Self {
            work_error_len:0,
            // always:&GrammarNode::Always,
            // non_term_cache:Default::default(),
            // // prev_non_term_only:true,
            // // stow_non_term_only:true,
            // hist_non_term_only:false,

            stk:Vec::with_capacity(INITIAL_CAP),
            step_count:0,


            expect_token_start2:top_primitives.clone(),
            expect_news2:Vec::with_capacity(INITIAL_CAP),
            expects2:Vec::with_capacity(INITIAL_CAP),
            expects_temp2:Vec::with_capacity(INITIAL_CAP),

            grammar_func,
            tokens_remaining:top_primitives.clone(),

            tokens_furthest:top_primitives.clone(),
            top_tokens: top_primitives,
            debug:false,
            // non_term_recursive_check:true,
            // non_term_visiteds_stk:Default::default(),
            // recurse_num:0,

            // groups:Default::default(),

            group_news2:Vec::with_capacity(INITIAL_CAP),
            groups2:Vec::with_capacity(INITIAL_CAP),

            stow_news: Vec::with_capacity(INITIAL_CAP),

            // hist_stows_stk:Default::default(),
            stows:Vec::with_capacity(INITIAL_CAP),
            // stow_groups1:Default::default(),
            // // hist_stows_prevs:Default::default(),
            // // hist_stows_elements: Default::default(),
            // // hist_prevs: Default::default(),
            // hist_fails:Default::default(),

            // // hist_stows_stk: Default::default(),
            // // hist_ends_stk: Default::default(),

            was_news:Vec::with_capacity(INITIAL_CAP),
            wases:Vec::with_capacity(INITIAL_CAP),
            // wases:vec![None],
            // hads:Default::default(),
            // had:None,

            stow_disable:false,
        }


    }

    // pub fn set_non_term_recursive_check(&mut self,non_term_recursive_check:bool) {
    //     self.non_term_recursive_check=non_term_recursive_check;
    // }

    fn init(&mut self,start_non_term:NT,) -> Result<(),GrammarWalkError<'g,NT>> {
        // self.non_term_cache.clear(); //not necessary ...

        self.stk.clear();

        //
        self.tokens_remaining=self.top_tokens.clone();
        self.tokens_furthest=self.top_tokens.clone();

        //
        self.stk.push(Work{
            // grammar:Rc::new(GrammarNode::Error(GrammarWalkError::FailedParse)),
            grammar:&GrammarNode::Error(""),
            // grammar_ind:0,
            work_success_len:0,work_fail_len:0,
            tokens:self.top_tokens.clone(),
            // group_ind: 0, group_len: 1,

            group_new_len2:0,
            group_len2:0,

            // visiteds:Default::default(),
            // non_term_visiteds_stk_len:0,
            // grammar_debug_len: 0,
            // and_id: 0,

            grammar_ind:0,
            user:false,
            first:false,
            // stow:false,
            // or_id:0,
            // and_first:false,

            stow_new_len:0,


            // hist_stows_stk_len:0,
            // hist_ends_stk_len:1,

            // hist_stows_stk_len:0,

            // hist_stows_ind: 0,
            stow_len: 0,

            // hist_fails_len:0,

            // in_or:false,
            // can_hist_stow:false,

            // hist_prevs_ind: 0,
            // hist_prevs_len: 0,


            // in_expect:false,

            // expect_ind1:None,
            // expect_len1:0,

            expect_new_len2:0,
            expect_len2:0,

            // was_start_ind:0,
            // was_ind:0,
            // was_len:0,

            // had_ind:0,
            // had_len:0,

            was_new_len:0,
            was_ind:0,

            // trim:false,

        });

        //
        self.work_error_len=self.stk.len();

        //
        let fail_len=self.stk.len();

        //no needed, but allows takeables2 to finish, for debugging purposes
        self.stk.push(Work{
            grammar : &GrammarNode::Always, //self.always.clone(),
            // grammar_ind:0,
            work_success_len:0,
            work_fail_len:0, //not used
            tokens:self.top_tokens.clone(),

            // group_ind: 0, group_len: 1,

            group_new_len2:0,
            group_len2:0,

            // visiteds:Default::default(),
            // non_term_visiteds_stk_len:0,
            // grammar_debug_len: 1,
            // and_id: 0,

            grammar_ind:0,
            user:true,
            first:false,
            // stow:false,
            // or_id:0,
            // and_first:false,

            // in_or:false,
            // can_hist_stow:false,

            stow_new_len:0,


            // hist_stows_stk_len:0,
            // hist_ends_stk_len:1,

            // hist_stows_stk_len:0,

            // hist_stows_ind: 0,
            stow_len: 0,

            // hist_fails_len:0,

            // hist_prevs_ind: 0,
            // hist_prevs_len: 0,

            // in_expect:false,

            // expect_ind1:None,
            // expect_len1:0,

            expect_new_len2:0,
            expect_len2:0,

            // was_start_ind:0,
            // was_ind:0,
            // was_len:0,
            // had_ind:0,
            // had_len:0,

            was_new_len:0,
            was_ind:0,

            // trim:false,
        });

        //
        let success_len=self.stk.len();

        //start
        {
            let grammar=self.get_non_term(start_non_term)?;
            // let grammar=if let Some(g)=(self.grammar_func)(start_non_term) {
            //     g
            // } else {
            //     Rc::new(GrammarNode::Error(GrammarWalkError::MissingNonTerm(start_non_term)))
            // };

            self.stk.push(Work{
                grammar, //:(self.grammar_func)(start_non_term),
                // grammar_ind:0,
                // success_len:0,
                work_success_len: success_len,
                work_fail_len: fail_len, //1
                tokens:self.top_tokens.clone(),
                // group_ind: 0, group_len: 1,

                group_new_len2:0,
                group_len2:0,

                // visiteds:Default::default(),
                // non_term_visiteds_stk_len:0,
                // grammar_debug_len: 1,
                // and_id: 0,

                grammar_ind:0,
                user:true,
                first:false,
                // stow:false,
                // or_id:0,
                // and_first:false,

                // in_or:false,
                // can_hist_stow:false,

                stow_new_len:0,
                // hist_stows_stk_len:0,
                // hist_ends_stk_len:1,

                // hist_stows_stk_len:0,

                // hist_stows_ind: 0,
                stow_len: 0,

                // hist_fails_len:0,

                // hist_prevs_ind: 0,
                // hist_prevs_len: 0,

                // in_expect:false,

                // expect_ind1:None,
                // expect_len1:0,

                expect_new_len2:0,
                expect_len2:0,

                // was_start_ind:0,
                // was_ind:0,
                // was_len:0,
                // had_ind:0,
                // had_len:0,

                was_new_len:0,
                was_ind:0,

                // trim:false,
            });
        }

        //
        // self.groups=vec![TempGroup{
        //     name: None,
        //     parent: 0,
        //     tokens:self.top_tokens.clone(),
        //     trim:false,
        // }];

        //
        // self.group_news2=vec![TempGroupNew2{
        //     name: "",
        //     tokens:self.top_tokens.clone(),
        //     trim:false,
        //     group_len2:0,
        // }];

        self.group_news2.clear();
        self.groups2.clear();

        //
        // self.non_term_visiteds_stk.clear(); //not necessary really...

        //
        self.stow_news.clear();

        // self.hist_stows_stk.clear();
        self.stows.clear();
        // self.stow_groups1.clear();
        // // self.hist_stows_prevs.clear();

        // // self.hist_stows_elements.clear();
        // // self.hist_prevs.clear();
        // self.hist_fails.clear();


        self.was_news.clear();
        self.wases.clear();
        // self.had=None;
        // self.hads.clear();

        // self.hist_stows_stk.clear(); //don't need initial one because don't need to store begins before an Or exists
        // // self.hist_ends_stk.clear();
        // self.hist_ends_stk=vec![Default::default()]; //need an initial one because require ends regardless of an Or existing

        //
        self.step_count=0;

        self.expect_token_start2=self.top_tokens.clone();
        self.expect_news2.clear();
        self.expects2.clear();
        // self.expects_temp2.clear(); //not needed

        Ok(())

    }

    // fn grammar_stow(&mut self,cur :Work<'g,NT,P,GR,TS>,) {
    //     let GrammarNode::Stow(g, )=cur.grammar else{panic!("");};

    //     //
    //     let stow_new_len=self.hist_news_add(&cur);

    //     //
    //     self.stk.push(Work {
    //         grammar: g.clone(),

    //         work_success_len: cur.work_success_len,
    //         work_fail_len: cur.work_fail_len,
    //         tokens: cur.tokens,
    //         group_ind: cur.group_ind,
    //         group_len: cur.group_len,

    //         grammar_ind:0,
    //         user:true,
    //         first:cur.first,
    //         stow:cur.stow,
    //         // or_id:cur.or_id,

    //         stow_new_len,

    //         stow_len: cur.stow_len,

    //         in_expect:cur.in_expect,

    //         expect_ind1:cur.expect_ind1,
    //         expect_len1:cur.expect_len1,

    //         expect_new_len2:cur.expect_new_len2,
    //         expect_len2:cur.expect_len2,

    //         was_new_len:cur.was_new_len,
    //         was_ind:cur.was_ind,
    //     });
    // }
    fn grammar_not(&mut self,cur :Work<'g,NT,P,GR,TS>,) {
        let GrammarNode::Not(g,  )=cur.grammar else{panic!("");};

        //
        let work_always_len2=self.stk.len();

        //
        self.stk.push(Work {
            grammar: &GrammarNode::Always,

            work_success_len: cur.work_success_len,
            work_fail_len: cur.work_fail_len, //not used
            tokens: cur.tokens.clone(),
            // group_ind: cur.group_ind,
            // group_len: cur.group_len,

            group_new_len2:cur.group_new_len2,
            group_len2:cur.group_len2,

            grammar_ind:0,
            user:false,
            first:false, //should set?

            stow_new_len:cur.stow_new_len,
            stow_len: cur.stow_len,

            expect_new_len2:cur.expect_new_len2,
            expect_len2:cur.expect_len2,


            was_new_len:cur.was_new_len,
            was_ind:cur.was_ind,

        });

        //
        let work_never_len2=self.stk.len();

        //
        self.stk.push(Work {
            grammar: &GrammarNode::Never,

            work_success_len: cur.work_success_len, //not used
            work_fail_len: cur.work_fail_len,
            tokens: cur.tokens.clone(),
            // group_ind: cur.group_ind,
            // group_len: cur.group_len,

            group_new_len2:cur.group_new_len2,
            group_len2:cur.group_len2,

            grammar_ind:0,
            user:false,
            first:false, //should set?

            stow_new_len:cur.stow_new_len,
            stow_len: cur.stow_len,

            expect_new_len2:cur.expect_new_len2,
            expect_len2:cur.expect_len2,


            was_new_len:cur.was_new_len,
            was_ind:cur.was_ind,

        });

        //
        self.stk.push(Work {
            grammar: g,

            work_success_len: work_never_len2,
            work_fail_len: work_always_len2,

            tokens: cur.tokens.clone(),
            // group_ind: cur.group_ind,
            // group_len: cur.group_len,

            group_new_len2:cur.group_new_len2,
            group_len2:cur.group_len2,

            grammar_ind:0,
            user:true,
            first:cur.first, //cur.from_user &&  //only want to know about grammars added by user, not the walker, could check from_user elsewhere,
            // stow:cur.stow, //if *stow_first {true} else {cur.stow},

            stow_new_len:cur.stow_new_len,

            stow_len: cur.stow_len,

            // in_expect:cur.in_expect,

            expect_new_len2:cur.expect_new_len2,
            expect_len2:cur.expect_len2,

            was_new_len:cur.was_new_len,
            was_ind:cur.was_ind,

        });
    }
    fn grammar_was(&mut self,cur :Work<'g,NT,P,GR,TS>,) {
        let GrammarNode::Has(g,  )=cur.grammar else{panic!("");};

        //
        // let stow_new_len=self.hist_news_add(&cur);

        //
        // let was_ind=self.wases.len();
        // let was_ind=cur.was_ind+1;
        // let was_ind=cur.was_len;
        // self.wases.push(TempWas{name});
        // let was_len=cur.was_len+1; //self.wases.len();


        self.was_news.push(TempWas{name:g});
        // let was_new_len=cur.was_new_len+1;//self.was_news.len();
        let was_new_len=self.was_news.len();

        //
        self.stk.push(Work {
            grammar: g,

            work_success_len: cur.work_success_len,
            work_fail_len: cur.work_fail_len,
            tokens: cur.tokens.clone(),

            // group_ind: cur.group_ind,
            // group_len: cur.group_len,

            group_new_len2:cur.group_new_len2,
            group_len2:cur.group_len2,

            grammar_ind:0,
            user:true,
            first:cur.first,
            // stow:cur.stow,
            // or_id:cur.or_id,

            // stow_new_len,
            stow_new_len:cur.stow_new_len,

            stow_len: cur.stow_len,

            // hist_fails_len: cur.hist_fails_len,

            // hist_prevs_ind: cur.hist_prevs_ind,
            // hist_prevs_len: cur.hist_prevs_len,

            // in_expect:cur.in_expect,

            // expect_ind1:cur.expect_ind1,
            // expect_len1:cur.expect_len1,

            expect_new_len2:cur.expect_new_len2,
            expect_len2:cur.expect_len2,

            // was_start_ind:cur.was_start_ind,
            // // was_ind:cur.was_ind,
            // was_ind,
            // was_len,
            // had_ind:cur.had_ind,
            // had_len:cur.had_len,

            was_new_len,
            was_ind:cur.was_ind,

            // trim:cur.trim,
        });
    }

    fn grammar_had(&mut self,cur :Work<'g,NT,P,GR,TS>,) {
        let GrammarNode::Had(name,)=cur.grammar else{panic!("");};

      //
        // let _hist_news_len=self.hist_news_add(&cur);
        // self.hist_stows_clear(&cur);


        //
        if
            // // self.had.as_ref().map(|x|x.name) == Some(*name)
            // // self.wases[cur.was_ind..].iter().find(|x|x.name==*name).map(|x|x.name)==Some(*name)
            // // self.wases.get(cur.was_ind).map(|x|x.name)==Some(*name)
            // self.wases.last().map(|x|x.name)==Some(*name)
        self.wases.last().map(|x|x.name.eq(name)).unwrap_or_default()

            // // self.hist_ends_stk.last().unwrap().elements
            // //     .iter().find(|x|x.grammar.eq(g)).is_some()
            // //     // .contains_key(&g)
            // // self.hist_prevs[cur.hist_prevs_ind..].iter().find(|x|x.grammar.eq(g)).is_some()
        {

            //
            if self.debug {
                println!("-------- had success");
            }

            // self.stk.truncate(cur.success_len);
            // self.group_set_trim(cur.group_ind,cur.tokens.clone(),false );
            self.group_set_trim2(cur.group_new_len2,cur.tokens.clone(),false);
            self.work_stk_truncate(cur.work_success_len);

            //whats to stop a and(X, many(prev(X))) ?
            self.handle_exit_last_many(&cur); //this

            //
            // self.hist_news_truncate_to_last(); //why on success??
            self.update_tokens(cur.tokens.clone(),true);

            self.stow_clear(&cur); //before hist

            // self.groups_truncate2(&cur);
            // self.groups_on_success(cur.group_ind,cur.group_len,cur.tokens.clone());
            self.groups_on_success2(
                // cur.group_len2,
                cur.group_new_len2, cur.tokens.clone(),);
            self.was_on_success(false); //before hist

            self.hist_on_success(cur.grammar,cur.tokens.clone(),false,);
            self.expect_on_success2();
            // self.expect_on_success1();
        } else {
            //
            if self.debug {
                println!("-------- had fail");
            }

            //
            // self.stk.truncate(cur.fail_len);
            self.work_stk_truncate(cur.work_fail_len);
            self.update_tokens(cur.tokens.clone(),false);
            // // self.revert_last_hist_news();
            self.hist_on_fail();
            self.was_on_fail();
            // self.groups_on_fail();
            self.groups_on_fail2();
            //don't add expected, let user manually add one
            // // // let _expected_news_len=self.add_expected_new(&cur);
            // // // let (_expected_ind,_expecteds_len)=self.add_expected2(&cur);

            // // self.submit_expected_news(&cur);
            self.expect_on_fail2();
            // self.expect_on_fail1();
        }
    }

    fn grammar_expect(&mut self,cur :Work<'g,NT,P,GR,TS>,) {
        let GrammarNode::Expect(g,_, )=cur.grammar else{panic!("");};

        //
        // // let expected_news_len=self.add_expected_new(&cur);
        // let (expect_ind1,expect_len1)=self.add_expect1(&cur);
        // // let stow_new_len=self.hist_news_add(&cur);

        let expect_new_len2=self.add_expect_new2(&cur);

        //
        self.stk.push(Work {
            grammar: g,
            // grammar_ind:0,
            work_success_len: cur.work_success_len,
            work_fail_len: cur.work_fail_len,
            tokens: cur.tokens.clone(),

            // group_ind: cur.group_ind,
            // group_len: cur.group_len,

            group_new_len2:cur.group_new_len2,
            group_len2:cur.group_len2,

            // visiteds:cur.visiteds,
            // non_term_visiteds_stk_len:cur.non_term_visiteds_stk_len,
            // grammar_debug_len: cur.grammar_debug_len+1,
            // and_id:cur.and_id,

            grammar_ind:0,
            user:true,
            first:cur.first,
            // stow:cur.stow,

            // or_id:cur.or_id,
            // and_first:cur.and_first,

            // in_or:cur.in_or,
            // can_hist_stow:false,

            // stow_new_len,
            stow_new_len:cur.stow_new_len,
            // hist_stows_stk_len:cur.hist_stows_stk_len,
            // hist_ends_stk_len:cur.hist_ends_stk_len,

            // hist_stows_ind: cur.hist_stows_ind,
            stow_len: cur.stow_len,

            // hist_fails_len: cur.hist_fails_len,

            // hist_stows_stk_len:cur.hist_stows_stk_len,

            // hist_prevs_ind: cur.hist_prevs_ind,
            // hist_prevs_len: cur.hist_prevs_len,

            // expected_news_len,
            // // expected_news_len:cur.expected_news_len,
            // expect_len:cur.expect_len,

            // in_expect:true,

            // expect_ind1,
            // expect_len1,



            expect_new_len2,
            expect_len2:cur.expect_len2,

            // expect_ind:cur.expect_ind,
            // expect_len:cur.expect_len,


            // was_start_ind:cur.was_start_ind,
            // was_ind:cur.was_ind,
            // was_len:cur.was_len,
            // had_ind:cur.had_ind,
            // had_len:cur.had_len,

            was_new_len:cur.was_new_len,
            was_ind:cur.was_ind,

            // trim:cur.trim,
        });
    }

    fn grammar_group(&mut self,cur :Work<'g,NT,P,GR,TS>,) {
        let GrammarNode::Group(g,_, )=cur.grammar else{panic!("");};

        //
        // let (group_ind,group_len)=self.new_group(&cur); //name, cur.group_ind, cur.tokens
        // let stow_new_len=self.hist_news_add(&cur);

        let group_new_len2=self.new_group2(&cur);


        //
        self.stk.push(Work {
            grammar: g,
            // grammar_ind:0,
            work_success_len: cur.work_success_len,
            work_fail_len: cur.work_fail_len,
            tokens: cur.tokens.clone(),
            // group_ind,
            // group_len,


            group_new_len2,
            group_len2:cur.group_len2,
            // visiteds:cur.visiteds,
            // non_term_visiteds_stk_len:cur.non_term_visiteds_stk_len,
            // grammar_debug_len: cur.grammar_debug_len+1,
            // and_id:cur.and_id,

            grammar_ind:0,
            user:true,
            first:cur.first,
            // stow:cur.stow,

            // or_id:cur.or_id,
            // and_first:cur.and_first,

            // can_hist_stow:false,
            // stow_new_len,
            stow_new_len:cur.stow_new_len,

            // hist_stows_stk_len:cur.hist_stows_stk_len,
            // hist_ends_stk_len:cur.hist_ends_stk_len,

            // hist_stows_ind: cur.hist_stows_ind,
            stow_len: cur.stow_len,

            // hist_fails_len:cur.hist_fails_len,

            // hist_stows_stk_len:cur.hist_stows_stk_len,

            // hist_prevs_ind: cur.hist_prevs_ind,
            // hist_prevs_len: cur.hist_prevs_len,

            // expected_news_len:cur.expected_news_len,
            // expect_len:cur.expect_len,

            // in_expect:cur.in_expect,

            // expect_ind1:cur.expect_ind1,
            // expect_len1:cur.expect_len1,

            expect_new_len2:cur.expect_new_len2,
            expect_len2:cur.expect_len2,

            // was_start_ind:cur.was_start_ind,
            // was_ind:cur.was_ind,
            // was_len:cur.was_len,

            // had_ind:cur.had_ind,
            // had_len:cur.had_len,

            was_new_len:cur.was_new_len,
            was_ind:cur.was_ind,

            // trim:cur.trim,
        });
    }

    fn grammar_many(&mut self,cur :Work<'g,NT,P,GR,TS>,) {
        let GrammarNode::Many(g, min,max)=*cur.grammar else{panic!("");};

        //in always/prev they check if their success_ind is a many (which could be a problem if ands/ors were handled more efficiently),
        //  but could store maybe a many_id to check whether to exit? eg if id is eq, and/or tokens.inds.start is eq?
        //
        // let stow_new_len=self.hist_news_add(&cur);


        let was_ind=self.wases.len(); //why not use cur.was_ind?

        // //
        // if max!=0 && cur.grammar_ind+1==max {

        // }

        // //
        // if min!=0 && cur.grammar_ind<min {

        // }

        // //
        // if min==0 || cur.grammar_ind>=min {

        // }





        //many
        if max==0 ||
            cur.grammar_ind+1<max
        {
            self.stk.push(Work {
                // grammar: Rc::new(GrammarNode::Many(g.clone())),
                grammar:cur.grammar,
                // grammar_ind:0,
                work_success_len: cur.work_success_len,
                work_fail_len: cur.work_fail_len,
                tokens: cur.tokens.clone(),

                // group_ind: cur.group_ind,
                // group_len: cur.group_len,

                group_new_len2:cur.group_new_len2,
                group_len2:cur.group_len2,

                // visiteds:cur.visiteds.clone(),
                // non_term_visiteds_stk_len:cur.non_term_visiteds_stk_len,
                // grammar_debug_len: cur.grammar_debug_len,
                // and_id:cur.and_id,

                grammar_ind:cur.grammar_ind+1,
                user:false,
                first:false, //grmmar in many, after the frist one is parsed are no longer firsts
                // stow:cur.stow,

                // or_id:cur.or_id,
                // and_first:false,
                // can_hist_stow:false,

                // stow_new_len,
                stow_new_len:cur.stow_new_len,

                // hist_stows_stk_len:cur.hist_stows_stk_len,
                // hist_ends_stk_len:cur.hist_ends_stk_len,

                // hist_stows_ind: cur.hist_stows_ind,
                stow_len: cur.stow_len,

                // hist_fails_len:cur.hist_fails_len,

                // hist_stows_stk_len:cur.hist_stows_stk_len,

                // hist_prevs_ind: cur.hist_prevs_ind,
                // hist_prevs_len: cur.hist_prevs_len,

                // expected_news_len:cur.expected_news_len,
                // expect_len:cur.expect_len,

                // in_expect:cur.in_expect,

                // expect_ind1:cur.expect_ind1,
                // expect_len1:cur.expect_len1,

                expect_new_len2:cur.expect_new_len2,
                expect_len2:cur.expect_len2,

                // was_start_ind:cur.was_start_ind,
                // was_ind:cur.was_ind,
                // was_len:cur.was_len,

                // had_ind:cur.had_ind,
                // had_len:cur.had_len,


                was_new_len:cur.was_new_len,
                was_ind:cur.was_ind,

                // trim:cur.trim,
            });
        }

        //
        // let success_len2=self.stk.len();

        //
        let success_len2=if max==0 || cur.grammar_ind+1<max {self.stk.len()}else{cur.work_success_len};


        //always
        if //min==0 ||
            cur.grammar_ind>=min
        {
            self.stk.push(Work {
                grammar: &GrammarNode::Always, //self.always.clone(),
                // grammar_ind:0,
                work_success_len: cur.work_success_len,
                work_fail_len: 0, //fail is not used
                tokens: cur.tokens.clone(),
                // group_ind: cur.group_ind,
                // group_len: cur.group_len,

                group_new_len2:cur.group_new_len2,
                group_len2:cur.group_len2,

                // visiteds:cur.visiteds.clone(),
                // non_term_visiteds_stk_len:cur.non_term_visiteds_stk_len,
                // grammar_debug_len: cur.grammar_debug_len,
                // and_id:cur.and_id,

                grammar_ind:0,
                user:false,
                first:false,
                // stow:cur.stow,

                // or_id:cur.or_id,
                // and_first:false,
                // can_hist_stow:false,

                // stow_new_len,
                stow_new_len:cur.stow_new_len,

                // hist_stows_stk_len:cur.hist_stows_stk_len,
                // hist_ends_stk_len:cur.hist_ends_stk_len,

                // hist_stows_ind: cur.hist_stows_ind,
                stow_len: cur.stow_len,

                // hist_fails_len:cur.hist_fails_len,

                // hist_stows_stk_len:cur.hist_stows_stk_len,

                // hist_prevs_ind: cur.hist_prevs_ind,
                // hist_prevs_len: cur.hist_prevs_len,

                // expected_news_len:cur.expected_news_len,
                // expect_len:cur.expect_len,

                // in_expect:cur.in_expect,

                // expect_ind1:cur.expect_ind1,
                // expect_len1:cur.expect_len1,

                expect_new_len2:cur.expect_new_len2,
                expect_len2:cur.expect_len2,

                // was_start_ind:cur.was_start_ind,
                // was_ind:cur.was_ind,
                // was_len:cur.was_len,

                // had_ind:cur.had_ind,
                // had_len:cur.had_len,


                was_new_len:cur.was_new_len,
                // was_ind:cur.was_ind,
                was_ind,

                // trim:cur.trim,
            });
        }

        //
        // let fail_len2=self.stk.len();

        //

        let fail_len2=if cur.grammar_ind>=min {self.stk.len()}else{cur.work_fail_len};


        //inside
        self.stk.push(Work {
            grammar: g,
            // grammar_ind:0,
            work_success_len: success_len2,
            work_fail_len: fail_len2,
            tokens: cur.tokens.clone(),
            // group_ind: cur.group_ind,
            // group_len: cur.group_len,


            group_new_len2:cur.group_new_len2,
            group_len2:cur.group_len2,
            // visiteds:cur.visiteds,
            // non_term_visiteds_stk_len:cur.non_term_visiteds_stk_len,
            // grammar_debug_len: cur.grammar_debug_len+1,
            // and_id:cur.and_id,

            grammar_ind:0,
            user:true,
            first:cur.first,
            // stow:cur.stow,

            // or_id:cur.or_id,
            // and_first:cur.and_first,
            // can_hist_stow:false,

            // stow_new_len,
            stow_new_len:cur.stow_new_len,

            // hist_stows_stk_len:cur.hist_stows_stk_len,
            // hist_ends_stk_len:cur.hist_ends_stk_len,

            // hist_stows_ind: cur.hist_stows_ind,
            stow_len: cur.stow_len,

            // hist_fails_len:cur.hist_fails_len,

            // hist_stows_stk_len:cur.hist_stows_stk_len,

            // hist_prevs_ind: cur.hist_prevs_ind,
            // hist_prevs_len: cur.hist_prevs_len,

            // expected_news_len:cur.expected_news_len,
            // expect_len:cur.expect_len,

            // in_expect:cur.in_expect,

            // expect_ind1:cur.expect_ind1,
            // expect_len1:cur.expect_len1,

            expect_new_len2:cur.expect_new_len2,
            expect_len2:cur.expect_len2,

            // was_start_ind:cur.was_start_ind,
            // was_ind:cur.was_ind,
            // was_len:cur.was_len,

            // had_ind:cur.had_ind,
            // had_len:cur.had_len,


            was_new_len:cur.was_new_len,
            // was_ind:cur.was_ind,
            was_ind,

            // trim:cur.trim,
        });
    }

    fn grammar_non_term(&mut self,cur :Work<'g,NT,P,GR,TS>,) -> Result<(),GrammarWalkError<'g,NT>>{
        let GrammarNode::NonTerm(t)=cur.grammar else{panic!("");};

        //
        let stow_new_len=self.hist_news_add(&cur);
        // let visiteds=self.do_non_term_visiteds(t,cur.tokens,cur.visiteds)?;

        //
        // let grammar=if let Some(g)=(self.grammar_func)(t) {
        //     g
        // } else {
        //     Rc::new(GrammarNode::Error(GrammarWalkError::MissingNonTerm(t)))
        // };

        let grammar=self.get_non_term(t.clone())?;

        //
        self.stk.push(Work {
            grammar, //: (self.grammar_func)(t), //should return err on not found, instead of grammar never, should have error
            // grammar_ind:0,
            work_success_len: cur.work_success_len,
            work_fail_len: cur.work_fail_len,
            tokens: cur.tokens.clone(),
            // group_ind: cur.group_ind,
            // group_len: cur.group_len,

            group_new_len2:cur.group_new_len2,
            group_len2:cur.group_len2,
            // visiteds,
            // non_term_visiteds_stk_len:cur.non_term_visiteds_stk_len+1,
            // grammar_debug_len: cur.grammar_debug_len+1,
            // and_id:cur.and_id,

            grammar_ind:0,
            user:true,
            first:cur.first,
            // stow:cur.stow,

            // or_id:cur.or_id,
            // and_first:cur.and_first,

            // can_hist_stow:false,

            stow_new_len,
            // stow_new_len:cur.stow_new_len,

            // hist_stows_stk_len:cur.hist_stows_stk_len,
            // hist_ends_stk_len:cur.hist_ends_stk_len,

            // hist_stows_ind: cur.hist_stows_ind,
            stow_len: cur.stow_len,

            // hist_fails_len:cur.hist_fails_len,

            // hist_stows_stk_len:cur.hist_stows_stk_len,

            // hist_prevs_ind: cur.hist_prevs_ind,
            // hist_prevs_len: cur.hist_prevs_len,

            // expected_news_len:cur.expected_news_len,
            // expect_len:cur.expect_len,

            // in_expect:cur.in_expect,

            // expect_ind1:cur.expect_ind1,
            // expect_len1:cur.expect_len1,

            expect_new_len2:cur.expect_new_len2,
            expect_len2:cur.expect_len2,

            // was_start_ind:cur.was_start_ind,
            // was_ind:cur.was_ind,
            // was_len:cur.was_len,

            // had_ind:cur.had_ind,
            // had_len:cur.had_len,


            was_new_len:cur.was_new_len,
            was_ind:cur.was_ind,

            // trim:cur.trim,
        });

        Ok(())
    }

    fn grammar_error(&mut self,cur :Work<'g,NT,P,GR,TS>,) -> GrammarWalkError<'g,NT> {
        let GrammarNode::Error(e)=cur.grammar else{panic!("");};

        // if self.debug {
        //     println!("====error {:?} ",self.expected_loc,); //self.expecteds,
        // }

        //necesaary? any point to it?
        // if self.expecteds.is_empty() { // self.expected.0.is_zero()
        //     self.expected_loc=cur.primitives.loc();
        // }

        //
        self.expect_on_fail2();
        // self.expect_on_fail1();

        // self.expect_on_error2(&cur);
        // self.expect_on_error1(&cur);
        self.update_tokens(cur.tokens.clone(),false); //could be true, but would do nothing

        //
        // self.expect_news_drain(&cur); //necessary here? no since it is finishing here?

        //
        // return e.clone();
        GrammarWalkError::Error(e)
    }

    fn grammar_and(&mut self,cur :Work<'g,NT,P,GR,TS>,) {
        let GrammarNode::And(gs,  )=cur.grammar else{panic!("");};
        //

        if gs.is_empty() {return;}

        // let Some(head)=gs.first().cloned() else { return ; };
        let head=gs.get(cur.grammar_ind).unwrap();

        //
        // let stow_new_len=self.hist_news_add(&cur);

        //
        // println!("{}, {:?}",cur.grammar_ind,cur.grammar,);

        //
        // if cur.grammar_ind+1!=gs.len()
        // if gs.len()>1

        // // let gg=GrammarNode::And(Rc::new([&G]));
        // let mut gg:&[&i32]=&[&123];
        // gg=&[&123,&43];

        //
        // let work_fail_len= if cur.user && (
        //     (!(*stow) && gs.len()!=1)
        //     || (*stow && gs.len()!=1)
        // ) {
        //     //
        //     let work_fail_len=self.stk.len();

        //     //
        //     self.stk.push(Work {

        //         grammar:Rc::new(GrammarNode::Error),

        //         work_success_len: cur.work_success_len,
        //         work_fail_len: cur.work_fail_len,

        //         tokens: cur.tokens,

        //         group_ind: cur.group_ind,
        //         group_len: cur.group_len,

        //         user:false,
        //         first:false,

        //         stow_new_len:cur.stow_new_len,
        //         stow_len: cur.stow_len,

        //         // expect_ind:cur.expect_ind,
        //         // expect_len:cur.expect_len,

        //         expect_ind1:cur.expect_ind1,
        //         expect_len1:cur.expect_len1,

        //         expect_new_len2:cur.expect_new_len2,
        //         expect_len2:cur.expect_len2,


        //         was_new_len:cur.was_new_len,
        //         was_ind:cur.was_ind,
        //     });

        //     work_fail_len
        // } else {
        //     cur.work_fail_len
        // };

        // let work_fail_len= if *error_ind!=0 && cur.grammar_ind>=*error_ind {self.work_error_len}else{cur.work_fail_len};

        //

        // let not_end= gs.len() > 1;
        let not_end= cur.grammar_ind+1 != gs.len();
        //

        if //cur.grammar_ind+1!=gs.len()
            //cur.grammar_ind+1<gs.len()
            not_end
        // if let Some(rest)=gs.get(1..).and_then(|r|(!r.is_empty()).then_some(r.clone()))
        {


            // let rest=gs[1..];
            self.stk.push(Work {

                // grammar:Rc::new(GrammarNode::And(gs.clone(),*grammar_ind+1,*stow)),
                grammar:cur.grammar,

                work_success_len: cur.work_success_len,
                // work_fail_len, //: cur.work_fail_len,
                work_fail_len: cur.work_fail_len,


                tokens: cur.tokens.clone(), //not really necessary? since gets updated by always/primtitives

                // group_ind: cur.group_ind,
                // group_len: cur.group_len,

                group_new_len2:cur.group_new_len2,
                group_len2:cur.group_len2,

                grammar_ind:cur.grammar_ind+1,
                user:false,
                first:false,
                // stow:false,

                stow_new_len:cur.stow_new_len,
                stow_len: cur.stow_len,

                // in_expect:cur.in_expect,

                // expect_ind1:cur.expect_ind1,
                // expect_len1:cur.expect_len1,

                expect_new_len2:cur.expect_new_len2,
                expect_len2:cur.expect_len2,

                was_new_len:cur.was_new_len,
                was_ind:cur.was_ind,

                // trim:cur.trim,
            });
        }

        //
        let success_len=if not_end {self.stk.len()}else{cur.work_success_len};

        //
        self.stk.push(Work {
            grammar: head,
            // grammar_ind:0,
            work_success_len: success_len,
            work_fail_len: cur.work_fail_len,
            // work_fail_len : if *error_ind!=0 && cur.grammar_ind>=*error_ind {self.work_error_len}else{cur.work_fail_len},
            tokens: cur.tokens.clone(),
            // group_ind: cur.group_ind,
            // group_len: cur.group_len,


            group_new_len2:cur.group_new_len2,
            group_len2:cur.group_len2,

            // visiteds:cur.visiteds,
            // non_term_visiteds_stk_len:cur.non_term_visiteds_stk_len,
            // grammar_debug_len: cur.grammar_debug_len+1,

            // // and_id:cur.and_id+1,
            // and_id:if gs.len()==1{cur.and_id}else{cur.and_id+1}, //don't need if single element in And?

            grammar_ind:0,
            user:true,
            first:cur.first, //cur.from_user &&  //only want to know about grammars added by user, not the walker, could check from_user elsewhere,
            // stow:cur.stow, //if *stow_first {true} else {cur.stow},
            // or_id:cur.or_id,
            // and_first:true,

            // can_hist_stow:cur.or_first,

            // stow_new_len,
            stow_new_len:cur.stow_new_len,

            // hist_stows_stk_len:cur.hist_stows_stk_len,
            // hist_ends_stk_len:cur.hist_ends_stk_len,

            // hist_stows_ind: cur.hist_stows_ind,
            stow_len: cur.stow_len,

            // hist_fails_len:cur.hist_fails_len,

            // hist_stows_stk_len:cur.hist_stows_stk_len,

            // hist_prevs_ind: cur.hist_prevs_ind,
            // hist_prevs_len: cur.hist_prevs_len,

            // expected_news_len:cur.expected_news_len,
            // expect_len:cur.expect_len,

            // in_expect:cur.in_expect,

            // expect_ind1:cur.expect_ind1,
            // expect_len1:cur.expect_len1,

            expect_new_len2:cur.expect_new_len2,
            expect_len2:cur.expect_len2,

            // was_start_ind:cur.was_start_ind,
            // was_ind:cur.was_ind,
            // was_len:cur.was_len,

            // had_ind:cur.had_ind,
            // had_len:cur.had_len,

            was_new_len:cur.was_new_len,
            was_ind:cur.was_ind,

            // trim:cur.trim,
        });
    }

    fn grammar_or(&mut self,cur :Work<'g,NT,P,GR,TS>,) {
        let GrammarNode::Or(gs,)=cur.grammar else{panic!("");};

        if gs.is_empty() {return;}

        //
        // let Some(head)=gs.first().cloned() else { return; };
        // let Some(head)=gs.get(*grammar_ind).cloned() else { return; };
        let head=gs.get(cur.grammar_ind).unwrap();
        //
        // if cur.grammar_ind==gs.len() {return;}
        // let head=gs.get(cur.grammar_ind).unwrap().clone();


        //
        // let stow_new_len=self.hist_news_add(&cur);
        // let hist_stows_stk_len=self.hist_stows_stk_push(&cur);
        let stow_len=self.hist_stows_push(&cur);


        // let hist_fails_len=self.hist_fails_push(&cur);
        // // let hist_ends_stk_len=self.hist_ends_stk_push(&cur);
        // // let hist_stows_ind=if !cur.is_first{cur.stow_len}else{cur.hist_stows_ind};

        //
        // // let was_ind = if cur.from_user && !cur.first {cur.was_len} else {cur.was_ind}; //self.wases.len()
        // let was_start_ind = if cur.from_user && !cur.first {cur.was_len} else {cur.was_start_ind}; //self.wases.len()

        let was_ind = if cur.user && !cur.first {self.wases.len()} else {cur.was_ind}; //self.wases.len()


        // //on a new OR first, this sets a new hist_prevs_ind
        // let (hist_prevs_ind,hist_prevs_len) =
        //     if cur.from_user && !cur.first //cur.hist_prevs_ind is already 0 for the first, so only need for further ORs
        //     {(self.hist_prevs.len(),self.hist_prevs.len())}
        //     else{(cur.hist_prevs_ind,cur.hist_prevs_len)};

        // println!("cur.from_user={}, cur.first={} : {:?}, {:?}",
        //     cur.from_user, cur.first,
        //     (self.hist_prevs.len(),self.hist_prevs.len()),
        //     (cur.hist_prevs_ind,cur.hist_prevs_len),
        // );
        // let hist_ends_ind=if cur.is_first{}else{};

        //
        if cur.grammar_ind+1!=gs.len()
        // if let Some(rest)=gs.get(1..).and_then(|r|(!r.is_empty()).then_some(r))
        {
            self.stk.push(Work {
                // grammar: Rc::new(GrammarNode::Or(gs.clone(),*grammar_ind+1)),
                grammar:cur.grammar,
                // grammar_ind:0,
                // grammar:cur.grammar,
                // grammar_ind:cur.grammar_ind+1,

                work_success_len: cur.work_success_len,
                work_fail_len: cur.work_fail_len,
                tokens: cur.tokens.clone(),
                // group_ind: cur.group_ind,
                // group_len: cur.group_len,

                group_new_len2:cur.group_new_len2,
                group_len2:cur.group_len2,
                // visiteds:cur.visiteds.clone(),
                // non_term_visiteds_stk_len:cur.non_term_visiteds_stk_len,
                // grammar_debug_len: cur.grammar_debug_len,
                // and_id:cur.and_id,

                grammar_ind:cur.grammar_ind+1,
                user:false,
                first:cur.first,
                // stow:cur.stow,

                // or_id:cur.or_id,
                // and_first:cur.and_first,
                // can_hist_stow:false,

                // stow_new_len,
                stow_new_len:cur.stow_new_len,
                // hist_fails_len:stow_len,

                // hist_stows_stk_len,
                // hist_ends_stk_len,

                // hist_stows_ind,
                // stow_len: cur.stow_len,

                // hist_stows_stk_len,
                stow_len,

                // hist_prevs_ind: cur.hist_prevs_ind,
                // hist_prevs_len: cur.hist_prevs_len,
                // hist_prevs_ind,
                // hist_prevs_len,

                // expected_news_len:cur.expected_news_len,
                // expect_len:cur.expect_len,

                // in_expect:cur.in_expect,

                // expect_ind1:cur.expect_ind1,
                // expect_len1:cur.expect_len1,

                expect_new_len2:cur.expect_new_len2,
                expect_len2:cur.expect_len2,

                // // was_start_ind:cur.was_start_ind,
                // was_start_ind,
                // // was_ind,
                // was_ind:cur.was_ind,
                // was_len:cur.was_len,
                // had_ind:cur.had_ind,
                // had_len:cur.had_len,

                was_new_len:cur.was_new_len,
                // was_ind:cur.was_ind,
                was_ind,

                // trim:cur.trim,
            });
        }

        //

        // let not_end= gs.len() > 1;
        let not_end= cur.grammar_ind+1 != gs.len();

        let fail_len=if not_end {self.stk.len()}else{cur.work_fail_len};

        //
        self.stk.push(Work {
            grammar: head,
            // grammar_ind:0,
            work_success_len: cur.work_success_len,
            work_fail_len: fail_len,
            tokens: cur.tokens.clone(),
            // group_ind: cur.group_ind,
            // group_len: cur.group_len,

            group_new_len2:cur.group_new_len2,
            group_len2:cur.group_len2,
            // visiteds:cur.visiteds,
            // non_term_visiteds_stk_len:cur.non_term_visiteds_stk_len,
            // grammar_debug_len: cur.grammar_debug_len+1,
            // and_id:cur.and_id,

            grammar_ind:0,
            user:true,
            first:true,
            // stow:cur.stow,

            // or_id:cur.or_id,
            // and_first:cur.and_first,
            // can_hist_stow:false,

            // stow_new_len,
            stow_new_len:cur.stow_new_len,

            // hist_stows_stk_len,
            stow_len,
            // hist_fails_len:stow_len,
            // hist_ends_stk_len,

            // hist_stows_ind,
            // stow_len: cur.stow_len,
            // hist_prevs_ind: cur.hist_prevs_ind,
            // hist_prevs_len: cur.hist_prevs_len,
            // hist_prevs_ind,
            // hist_prevs_len,

            // expected_news_len:cur.expected_news_len,
            // expect_len:cur.expect_len,

            // in_expect:cur.in_expect,

            // expect_ind1:cur.expect_ind1,
            // expect_len1:cur.expect_len1,

            expect_new_len2:cur.expect_new_len2,
            expect_len2:cur.expect_len2,

            // // was_start_ind:cur.was_start_ind,
            // was_start_ind,
            // // was_ind,
            // was_ind:cur.was_ind,
            // was_len:cur.was_len,
            // had_ind:cur.had_ind,
            // had_len:cur.had_len,


            was_new_len:cur.was_new_len,
            // was_ind:cur.was_ind,
            was_ind,

            // trim:cur.trim,
        });
    }



    // fn grammar_prev(&mut self,cur :Work<'g,NT,P,GR,TS>,) {
    //     let GrammarNode::Prev(g)=cur.grammar else {panic!("");};
    //     //
    //     let _hist_news_len=self.hist_news_add(&cur);
    //     // self.hist_stows_clear(&cur);


    //     //
    //     if
    //         // self.hist_ends_stk.last().unwrap().elements
    //         //     .iter().find(|x|x.grammar.eq(g)).is_some()
    //         //     // .contains_key(&g)
    //         self.hist_prevs[cur.hist_prevs_ind..].iter().find(|x|x.grammar.eq(g)).is_some()
    //     {
    //         // self.stk.truncate(cur.success_len);
    //         self.work_stk_truncate(cur.work_success_len);

    //         //whats to stop a and(X, many(prev(X))) ?
    //         self.handle_exit_last_many(&cur); //this

    //         //
    //         // self.hist_news_truncate_to_last(); //why on success??
    //         self.update_tokens(&cur,true);
    //         self.groups_on_success(&cur);
    //         self.hist_on_success(&cur,false,);
    //         self.expected2_on_success();
    //     } else {
    //         // self.stk.truncate(cur.fail_len);
    //         self.work_stk_truncate(cur.work_fail_len);
    //         self.update_tokens(&cur,false);
    //         // // self.revert_last_hist_news();
    //         self.hist_on_fail();
    //         self.groups_on_fail();
    //         //don't add expected, let user manually add one
    //         // // // let _expected_news_len=self.add_expected_new(&cur);
    //         // // // let (_expected_ind,_expecteds_len)=self.add_expected2(&cur);

    //         // // self.submit_expected_news(&cur);
    //         self.expected2_on_fail();
    //     }
    // }

    fn grammar_always(&mut self,cur :Work<'g,NT,P,GR,TS>,) {
        //
        if self.debug {
            println!("-------- always success");
        }

        //
        // self.stk.truncate(cur.success_len);
        // self.group_set_trim(cur.group_ind,cur.tokens.clone(),false);
        self.group_set_trim2(cur.group_new_len2,cur.tokens.clone(),false);

        self.work_stk_truncate(cur.work_success_len);
        // let _hist_news_len=self.hist_news_add(&cur);
        // self.hist_stows_clear(&cur);
        self.handle_exit_last_many(&cur);
        self.update_tokens(cur.tokens.clone(),true);

        self.stow_clear(&cur); //before hist

        // self.groups_truncate2(&cur);
        // self.groups_on_success(cur.group_ind,cur.group_len,cur.tokens.clone()); //here
        self.groups_on_success2(
            // cur.group_len2,
            cur.group_new_len2, cur.tokens.clone(),);
        self.was_on_success(false); //before hist
        self.hist_on_success(cur.grammar,cur.tokens.clone(),false);

        //why was this previously commented out?
        //  because grammar could finish without parsing anything due to optionals
        //  and then not report any errors
        // self.expect_on_success2();

        if self.expect_token_start2.inds2().start > cur.tokens.inds2().start {
            self.expect_on_success2();
        }
    }

    fn grammar_never(&mut self,cur :Work<'g,NT,P,GR,TS>,) {
        //
        if self.debug {
            println!("-------- never fail");
        }

        //
        self.work_stk_truncate(cur.work_fail_len);
        self.update_tokens(cur.tokens.clone(),false);
        self.hist_on_fail();
        self.was_on_fail();
        self.expect_on_fail2();
        // self.expect_on_fail1();
        // self.groups_on_fail();
        self.groups_on_fail2();

    }
    fn grammar_try_from_hist_fails(&mut self,cur :&Work<'g,NT,P,GR,TS>) -> bool {
        if self.stow_disable {return  false;}
        let GrammarNode::NonTerm(non_term)=cur.grammar else {return false;};

         //
        if !cur.user || !cur.first {return false;} // !(cur.from_user && cur.is_first)
        if cur.stow_len==0 {return false;}

        //
        // let hist_fail=&self.hist_fails[cur.hist_fails_len-1];

        let hist_stow=&self.stows[cur.stow_len-1];
        // if !hist_stow.fail_vals.grammers.contains(&cur.grammar) {
        //     return false;
        // }

        let Some(stow_fail)=&hist_stow.fail else {return false;};

        // let Some(hist_fail)=&hist_stow.fail_val else {return false;};
        // let TempStowVal::Fail { grammar: hist_fail_grammar }=&hist_stow.val else {return false;};
        // if hist_fail.grammar!=cur.grammar {
        //     return false;
        //     // println!("--- checkkk")
        // }

        // if stow_fail.grammar!=cur.grammar { return false; }
        if stow_fail.non_term!=*non_term { return false; }

        //
        // self.stk.truncate(cur.fail_len);
        self.work_stk_truncate(cur.work_fail_len);
        self.update_tokens(cur.tokens.clone(),false);
        self.hist_on_fail();
        self.was_on_fail();
        self.expect_on_fail2();
        // self.expect_on_fail1();
        // self.groups_on_fail();
        self.groups_on_fail2();

        //
        if self.debug
        {
            println!("---- grabbed fail from or {non_term:?},",);
        }

        //
        true
    }

    fn grammar_try_from_hist_stows(&mut self,cur :&Work<'g,NT,P,GR,TS>) -> bool {
        if self.stow_disable {return  false;}
        let GrammarNode::NonTerm(non_term)=cur.grammar else {return false;};
        //
        if !cur.user || !cur.first {return false;} // !(cur.from_user && cur.is_first)
        // if cur.hist_stows_stk_len==0 {return false;}
        if cur.stow_len==0 {return false;}

        // if self.hist_non_term_only && !cur.grammar.is_non_term() {return false;}


        let hist_stow=&self.stows[cur.stow_len-1];
        // let Some(hist_stow_val)=&hist_stow.success_val else {return false;};


        // let Some(stow_success)=&hist_stow.success else {return false;};
        let Some(stow_success)=hist_stow.success.clone() else {return false;};

        // let TempStowVal::Success {
        //     grammar:hist_success_gramar,
        //     tokens_after:tokens_after,
        //     stow_groups_end,
        //     was:hist_was,
        // }=&hist_stow.val else {return false;};

        // //
        // if hist_stow_val.grammar!=cur.grammar {
        //     return false;
        // }

        //
        // if stow_success.grammar!=cur.grammar { return false; }
        if stow_success.non_term!=*non_term { return false; }

        //
        // self.stk.truncate(cur.success_len);

        // let temp_groups_end=hist_stow.success_val.as_ref().map(|x|x.stow_groups_end).unwrap_or(hist_stow.stow_groups_start);
        // // let temp_prevs_end=hist_stow.val.as_ref().map(|x|x.stow_prevs_end).unwrap_or(hist_stow.stow_prevs_start);
        // let temp_groups_end=hist_stow.success_val.as_ref().map(|x|x.stow_groups_end).unwrap_or(hist_stow.stow_groups_start);
        // let temp_groups_end=*stow_groups_end;

        // let stow_groups=&self.stow_groups1[hist_stow.stow_groups_start .. stow_success.stow_groups_end];
        // // let stow_prevs=&self.hist_stows_prevs[hist_stow.stow_prevs_start..temp_prevs_end];

        // //
        // // let group_ind_offset=stow_groups.first().map(|g|g.parent).unwrap_or_default();



        // //
        // let glen=self.groups.len();
        // // println!("===--- glen={glen}, cur.group_ind={}, cur.group_len={}",cur.group_ind,cur.group_len);

        // //add groups
        // self.groups.extend(stow_groups.iter().enumerate().map(|(_i,g)|{
        //     // println!("===--- {i}:p{}:{} = {}",g.parent,g.name, cur.group_ind+g.parent + if g.parent==0{0}else{glen});
        //     TempGroup{
        //         parent:if g.parent==0{cur.group_ind}else{glen+g.parent-1},
        //         ..g.clone()
        //     }
        // }));

        //
        // {

        //     let Some(last)=self.stk.last_mut() else {panic!("");};
        //     last.group_len2=stow_success.group_len2;
        // }

        // self.hist_prevs.extend_from_slice(stow_prevs);

        //
        if let TempStowWas::Was(temp_was)=&stow_success.was //&hist_stow_val.was
        {
            self.was_news.push(temp_was.clone());
        }

        //
        let was_prim= if let TempStowWas::Primitive=&stow_success.was //&hist_stow_val.was
            {true}else{false};

        //
        // let cur=Work {
        //     group_len:self.groups.len(),
        //     // tokens:hist_stow_val.tokens_after,
        //     tokens:stow_success.tokens_after.clone(),
        //     // was_new_len,
        //     // hist_ends_stk_len:todo!(),
        //     ..cur.clone()
        // };
        // let cur=0;
        //
        if self.debug {
            println!("-------- try success");
        }

        //
        let tokens_after=stow_success.tokens_after.clone();
        // let new_group_len1=self.groups.len();
        //

        self.group_set_trim2(cur.group_new_len2,cur.tokens.clone(),stow_success.trim2);
        // self.group_set_trim(cur.group_ind,cur.tokens.clone(),stow_success.trim1);

        self.work_stk_truncate(cur.work_success_len);
        self.update_tokens(tokens_after.clone(),true);
        // self.groups_on_success(cur.group_ind,new_group_len1,tokens_after.clone());
        self.groups_on_success2(
            // stow_success.group_len2,
            cur.group_new_len2, tokens_after.clone(),);
        self.was_on_success(was_prim); //before hist
        self.hist_on_success(cur.grammar,tokens_after.clone(),true,); //not needed? no.. if And(Z,Or(And(X,Y),X)), then will add that
        self.expect_on_success2();
        // self.expect_on_success1();

        //
        if self.debug {
            println!("---- grabbed success from or {:?},",cur.grammar);
        }

        //
        true
    }

    fn grammar_primitive(&mut self, cur:Work<'g,NT,P,GR,TS>,)
    {
        //
        // let _hist_news_len=self.hist_news_add(&cur);
        // self.hist_stows_clear(&cur);

        // let is_group_token_start=if cur.group_ind!=0 {cur.tokens.inds2().start==self.groups[cur.group_ind].tokens.inds2().start}
        //     else{false};

        //

        // if  !cur.grammar.is_eol() {
        //     while !cur.tokens.is_empty() {
        //         let x=cur.tokens.first().unwrap();
        //         if !x.is_eol() { break; }
        //         cur.tokens.next().unwrap();
        //     }
        // }

        //
        // let tokens_start=cur.tokens;

        //
        // if !cur.grammar.is_eol() {
        //     cur.tokens.trim();
        // }

        let GrammarNode::Primitive(p)=cur.grammar else {panic!("");};

        let mut after_tokens=cur.tokens.clone();


        if !p.is_trimmable() {
            // if
            //     self.groups[cur.group_ind].tokens.inds2().start == cur.tokens.inds2().start
            //     // cur.first
            //     b
            // {
            //     cur.trim=true;
            // }

                // cur.trim=true;

            after_tokens.trim2();
        }

        //

        let result=after_tokens.pop2(p);

        // //
        // let result=match cur.grammar {
        //     GrammarNode::String => { cur.tokens.pop_string().is_ok() },
        //     GrammarNode::Identifier => { cur.tokens.pop_identifier().is_ok() },
        //     GrammarNode::Int => {cur.tokens.pop_int().is_ok() },
        //     GrammarNode::Float => { cur.tokens.pop_float().is_ok() },
        //     GrammarNode::Symbol(s) => { cur.tokens.pop_with_symbol(s).is_ok() },
        //     GrammarNode::Keyword(s) => { cur.tokens.pop_with_keyword(s).is_ok() },
        //     GrammarNode::Eol => {cur.tokens.pop_eol().is_ok() },
        //     _ => {panic!("");}
        // };

        if result {
            //
            if self.debug {
                println!("-------- primitive success");
            }

            //
            // self.group_set_trim(cur.group_ind,cur.tokens.clone(),!p.is_trimmable());
            self.group_set_trim2(cur.group_new_len2,cur.tokens.clone(),!p.is_trimmable());

            // if is_group_token_start {
            //     let g=&mut self.groups[cur.group_ind];
            //     g.tokens=tokens_start;
            // }

            //
            self.work_stk_truncate(cur.work_success_len);
            self.update_tokens(after_tokens.clone(),true);

            self.stow_clear(&cur); //before hist

            // self.groups_truncate2(&cur);
            // self.groups_on_success(cur.group_ind,cur.group_len,after_tokens.clone());
            self.groups_on_success2(
                // cur.group_len2,
                cur.group_new_len2, after_tokens.clone(),);
            self.was_on_success(true); //before hist

            self.hist_on_success(cur.grammar,after_tokens.clone(),false); //after group2

            self.expect_on_success2();
            // self.expect_on_success1();

        } else {
            //
            if self.debug {
                println!("-------- primitive fail");
            }

            //
            // self.stk.truncate(cur.fail_len);
            self.work_stk_truncate(cur.work_fail_len);
            self.update_tokens(cur.tokens.clone(),false);
            self.hist_on_fail();
            self.was_on_fail();
            // // self.revert_last_hist_news();
            // self.update_hist_on_fail(&cur);
            // // let _expected_news_len=self.add_expected_new(&cur);
            // // self.submit_expected_news(&cur);

            // self.groups_on_fail();
            self.groups_on_fail2();

            // let (_expected_ind,_expecteds_len)=self.add_expect1(&cur);
            // let _expect_new_len2=self.add_expect_new2(&cur);

            self.expect_on_fail2();
            // self.expect_on_fail1();

        }
    }

    // fn work_on_success(&mut self,
    //     cur:&Work<'g,NT,P,GR,TS>,
    // ) {
    //     self.stk.truncate(cur.work_success_len);
    // }

    fn work_stk_truncate(&mut self,len:usize) {
        self.stk.truncate(len);
    }

    // fn work_on_fail(&mut self, cur:&Work<'g,NT,P,GR,TS>,) {
    //     self.stk.truncate(cur.work_fail_len);
    // }

    fn add_expect_new2(&mut self, cur:&Work<'g,NT,P,GR,TS>,) -> usize {
        //
        let expect_type=match cur.grammar {
            GrammarNode::Expect(_, name) => name,
           _ => {panic!("");}
        };

        //
        if self.debug {
            println!("----- expect added2  {expect_type:?}");
        }

        self.expect_news2.push(TempExpectNew2 {
            expect_type, tokens_start: cur.tokens.clone(), expect_len: cur.expect_len2,
        });

        self.expect_news2.len()
    }

    fn expect_on_error2(&mut self, ) {
        // println!("here---");
        self.expects2.retain(|x|x.tokens_start.inds2().start==self.expect_token_start2.inds2().start
        //    && if let TempExpectType::Expect("")=&x.expect_type {false} else {true}
        );
    }
    fn expect_on_success2(&mut self, ) {

        let Some(last)=self.stk.last_mut() else {return;}; //the func, not run on always... does now


        self.expect_news2.truncate(last.expect_new_len2);
        let furthest_start = self.expect_token_start2.inds2().start;


        //
        let drained_expects=self.expects2.drain(last.expect_len2 ..)
            .filter(|x|x.tokens_start.inds2().start==furthest_start)
            ;

        //
        self.expects_temp2.extend(drained_expects);
        // self.expects2.extend(self.expects_temp2.drain(0..));

        //google (remove dups)
        for item in self.expects_temp2.drain(0..) {
            let start_ind = item.tokens_start.inds2().start;

            if !self.expects2.iter().any(|x| {
                x.expect_type == item.expect_type && x.tokens_start.inds2().start == start_ind
            }) {
                self.expects2.push(item);
            }
        }

        //
        last.expect_len2=self.expects2.len();

    }

    // fn expect_on_fail2(&mut self, ) {

    //     let Some(last)=self.stk.last_mut() else {return;}; //the func, not run on always

    //     // let draineds=self.expect_news2.drain(last.expect_new_len2 ..).collect::<Vec<_>>();


    //     // // if cur.grammar.is_expect() && self.expect_news2.last().map(|x|x.expect_type.is_expect()).unwrap_or_default() {
    //     // // }

    //     // let token_start_ind_max=draineds.iter().map(|x|x.tokens_start.inds2().start).max().unwrap_or(self.expect_token_start2.inds2().start);

    //     // let draineds=draineds.into_iter().filter(|x|x.tokens_start.inds2().start==token_start_ind_max).collect::<Vec<_>>();

    //     // if self.expect_token_start2.inds2().start< token_start_ind_max {
    //     //     self.expects2.clear();
    //     // }

    //     // self.expects2.extend(drained.map(|x|TempExpect2 { expect_type: x.expect_type, tokens_start: x.tokens_start }));

    //     //
    //     let draineds=self.expect_news2.drain(last.expect_new_len2 ..); //here

    //     //first element with max token_ind
    //     let drained=draineds.rev().max_by(|x,y|x.tokens_start.inds2().start.cmp(&y.tokens_start.inds2().start));

    //     //
    //     if let Some(drained)=drained {
    //         // if let TempExpectType::Expect(_expect_name)=&drained.expect_type {

    //             if let Some(last_token_ind)= self.expects2
    //                 .get(drained.expect_len)
    //                 .map(|x|x.tokens_start.inds2().start)
    //             { //has self.expect.last
    //                 if //expect_name.is_empty() &&
    //                     drained.tokens_start.inds2().start== last_token_ind
    //                 { //replace
    //                     self.expects2.truncate(drained.expect_len);

    //                     if drained.tokens_start.inds2().start >= self.expect_token_start2.inds2().start {
    //                         self.expects2.push(TempExpect2 { expect_type: drained.expect_type, tokens_start: drained.tokens_start.clone() });
    //                     }
    //                 }
    //             } else {
    //                 if drained.tokens_start.inds2().start >= self.expect_token_start2.inds2().start {
    //                     self.expects2.push(TempExpect2 { expect_type: drained.expect_type, tokens_start: drained.tokens_start.clone() });
    //                 }
    //             }
    //         // } else {
    //         //     if drained.tokens_start.inds2().start >= self.expect_token_start2.inds2().start {
    //         //         self.expects2.push(TempExpect2 { expect_type: drained.expect_type, tokens_start: drained.tokens_start.clone() });
    //         //     }
    //         // }

    //         if drained.tokens_start.inds2().start > self.expect_token_start2.inds2().start {
    //             self.expect_token_start2=drained.tokens_start;
    //         }
    //     }

    //     //
    //     last.expect_len2=self.expects2.len();

    // }

    //google (for removing dups)
    fn expect_on_fail2(&mut self) {
        let Some(last) = self.stk.last_mut() else { return; };
        let draineds = self.expect_news2.drain(last.expect_new_len2..);
        let drained = draineds
            .rev()
            .max_by(|x, y| x.tokens_start.inds2().start.cmp(&y.tokens_start.inds2().start));

        if let Some(drained) = drained {
            let start_ind = drained.tokens_start.inds2().start;
            let furthest_ind = self.expect_token_start2.inds2().start;

            if let Some(last_token_ind) = self
                .expects2
                .get(drained.expect_len)
                .map(|x| x.tokens_start.inds2().start)
            {
                if start_ind == last_token_ind {
                    self.expects2.truncate(drained.expect_len);
                    if start_ind >= self.expect_token_start2.inds2().start
                        && !self.expects2.iter().any(|x| {
                            x.expect_type == drained.expect_type
                                && x.tokens_start.inds2().start == start_ind
                        })
                    {
                        self.expects2.push(TempExpect2 {
                            expect_type: drained.expect_type,
                            tokens_start: drained.tokens_start.clone(),
                        });
                    }
                }
            } else if start_ind >= self.expect_token_start2.inds2().start
                && !self.expects2.iter().any(|x| {
                    x.expect_type == drained.expect_type
                        && x.tokens_start.inds2().start == start_ind
                })
            {
                self.expects2.push(TempExpect2 {
                    expect_type: drained.expect_type,
                    tokens_start: drained.tokens_start.clone(),
                });
            }

            if start_ind > self.expect_token_start2.inds2().start {
                self.expect_token_start2 = drained.tokens_start;
            }
        }

        last.expect_len2 = self.expects2.len();
    }



    fn was_on_success(&mut self, //cur:&Work<'g,NT,P,GR,TS>,
        is_prim:bool,

    ) {
        //run before hist_on_success

        let Some(last)=self.stk.last_mut() else {return;};


        //
        // // let drained_was_new=self.was_news.drain(last.was_new_len ..).next();
        // self.was_news.truncate(last.was_new_len+1);
        // let drained_was_new=if self.was_news.len()==last.was_new_len {self.was_news.pop()} else {None};

        let drained_was_new=self.was_news.get(last.was_new_len).cloned();
        self.was_news.truncate(last.was_new_len);

        if let Some(drained_was_new)= drained_was_new {

            // last.was_ind=self.wases.len();
            self.wases.truncate(last.was_ind); //remove prev WAS
            self.wases.push(drained_was_new);
            // last.was_len2=self.wases.len();

            if self.debug {
                println!("----- was 0");
            }
        } else if is_prim { //cur.grammar.is_primtive() //should be not? no
            // let b=cur.grammar.is_primtive() || (cur.grammar.is_had()||cur.grammar.is_always());
            // self.wases.truncate(last.was_ind+1); //keep previous WAS, if there was one
            self.wases.truncate(last.was_ind);

            if self.debug {
                println!("----- was 1");
            }
        } else if last.was_ind!=self.wases.len() { //for had/always
            // println!("=======---===");

            //
            // self.wases.drain(last.was_ind..self.wases.len()-1);
            let x=self.wases.pop().unwrap();
            self.wases.truncate(last.was_ind);
            self.wases.push(x);

            //
            if self.debug {
                println!("----- was 2");
            }
            // let d=self.wases.drain(last.was_ind..self.wases.len()-1).map(|x|x.name).collect::<Vec<_>>();
            // println!("----- was 2: {d:?}");
        } else {
            if self.debug {
                println!("----- was 3");
            }
        }
        // self.was_news.truncate(last.was_new_len);

    }

    fn was_on_fail(&mut self, ) {
        let Some(last)=self.stk.last_mut() else {panic!("");}; //the func, not run on always

        if self.debug {
            println!("----- was 4 faill");
        }

        self.was_news.truncate(last.was_new_len);

        // if cur.was_ind==last.was_ind {
        //     self.wases.truncate(last.was_ind+1); //kee prev
        // } else {
            self.wases.truncate(last.was_ind);
        // }

        // self.wases.truncate(last.was_len);
        // // self.wases.truncate(last.was_ind+1);
    }

    fn hist_on_fail(&mut self,
        // cur:&Work<'g,NT,P,GR,TS>,
    ){
        if self.stow_disable {return;}
        let Some(last)=self.stk.last_mut() else {return;};
        // self.hist_prevs.truncate(last.hist_prevs_len);

        // println!("---- hist on fail {:?}",
        //     self.hist_prevs.drain(last.hist_prevs_len..).map(|x|x.grammar.clone()).collect::<Vec<_>>(),
        // );

        if last.stow_len!=0 {
            //
            // let mut drained_hist_news=self.hist_news.drain(last.stow_new_len ..);
            let mut drained_hist_news=self.stow_news[last.stow_new_len ..].iter();



            //
            // if self.debug && !drained_hist_news.is_empty() {
            //     // println!("----- adding to hist fails");
            // }

            //
            let hist_stow=&mut self.stows[last.stow_len-1];
            // //
            // for x in drained_hist_news.iter() {
            //     // if !x.is_first {continue;}
            //     if x.stow_len!=last.stow_len {continue;}
            //     if !(x.grammar.is_non_term() || x.grammar.is_and() || x.grammar.is_many()) {continue;}

            //     // self.hist_fails[last.hist_fails_len-1].grammers.insert(x.grammar.clone());
            //     hist_stow.fail_vals.grammers.insert(x.grammar.clone());
            // }


            // //
            if let Some(drained_hist_new)=drained_hist_news
                // .iter()
                .find(|x|{
                // x.is_first &&
                x.stow_len==last.stow_len
                // && (x.grammar.is_non_term() || x.grammar.is_and() || x.grammar.is_many())
            }) {
                // // self.hist_fails[last.hist_fails_len-1].grammar=drained_hist_new.grammar.clone();
                // hist_stow.fail_val=Some(TempHistFail{grammar:drained_hist_new.grammar.clone()});
                hist_stow.fail=Some(TempStowFail {
                    // grammar: drained_hist_new.grammar.clone()
                    non_term:drained_hist_new.non_term.clone(),
                });
            }

            // self.hist_news.truncate(last.stow_new_len);
        } else {
            // self.hist_news.truncate(last.stow_new_len);
        }

        //
        self.stow_news.truncate(last.stow_new_len);

        //
        let stow_len=last.stow_len;
        self.hist_stows_truncate(stow_len);

    }

    fn stow_clear(&mut self,cur:&Work<'g,NT,P,GR,TS>,) {
        if self.stow_disable {return;}
        if !cur.first || cur.stow_len==0 {
            return;
        }


        let hist_stow=&mut self.stows[cur.stow_len-1];

        // self.stow_groups1.truncate(hist_stow.stow_groups_start);


        if self.debug {
            let all_groups2a=self.groups2[0 .. cur.group_len2].iter().enumerate()
                    .map(|(i,x)|format!("g{i}:pgl:{}:{:?}",x.group_len2,x.name))
                    .collect::<Vec<_>>().join(", ");
            let all_groups2b=self.groups2[cur.group_len2 ..].iter().enumerate()
                    .map(|(i,x)|format!("g{i}:pgl:{}:{:?}",x.group_len2,x.name))
                    .collect::<Vec<_>>().join(", ");
            println!("-------- groups_truncate_stow_clear [{all_groups2a}] :: [{all_groups2b}]");
        }

        self.groups2.truncate(cur.group_len2);

        hist_stow.success=None;
    }

    // fn groups_truncate2(&mut self,cur:&Work<'g,NT,P,GR,TS>,) {

    //     self.groups2.truncate(cur.group_len2);
    // }

    fn hist_on_success(&mut self,
        cur_grammar:&GrammarNode<'g,NT,P,GR>,
        // cur_group_len:usize,
        cur_tokens:TS,
        // cur:&Work<'g,NT,P,GR,TS>,
        //what was this for again? something to do with not adding cur grammar to hist_stows?
        //  it was for not adding cur grammar to hist_new?
        // cur_first:bool,
        gotten:bool,
        // _hist_ends_remove_previous:bool,
    ) {
        if self.stow_disable {return;}
        //TODO: dont convert drained drained_hist_news to vec, copy straight to

        //should always be some (due to init), use panic instead of ret? no, it will end on an always if successful
        let Some(last)=self.stk.last_mut() else {return;};



        //add hist stows
        if last.stow_len!=0 { //cur.stow_len!=0 // && cur.stow_len==last.stow_len //that the hist_stows[ind] still exists
            //
            // let mut drained_hist_news=self.hist_news.drain(last.stow_new_len ..);
            let mut drained_hist_news=self.stow_news[last.stow_new_len ..].iter();
            //
            let drained_hist_new2=drained_hist_news
                // .iter()
                .find(|x|{

                // x.is_first
                 x.stow_len==last.stow_len
                //  && (x.grammar.is_non_term() || x.grammar.is_and() || x.grammar.is_many())

            });

            // println!("-------found {:?} : {:?}",drained_hist_new2,drained_hist_news.iter().map(|x|&x.grammar).collect::<Vec<_>>());
            //

            if let Some(drained_stow_new)=drained_hist_new2 {

                //
                if self.debug {
                    println!("------ hist_stows_set {}: {:?}", self.stows.len(),
                    // drained_stow_new.grammar,
                    drained_stow_new.non_term,
                 );
                }
                // println!("------ stowed {:?}",drained_hist_new2.grammar.clone());

                //
                // let hist_stow=self.hist_stows.last_mut().unwrap();
                let hist_stow=&mut self.stows[last.stow_len-1];

                //
                if !gotten {
                    // self.hist_stows_prevs.truncate(hist_stow.stow_prevs_start);
                }

                // self.hist_stows_prevs.extend(added_hist_prevs.iter().rev().cloned());

                //
                // self.stow_groups1.truncate(hist_stow.stow_groups_start);

                //
                // if self.groups.len()!=drained_stow_new.group_len {

                //     //
                //     let group_ind_offset=self.groups[drained_stow_new.group_len].parent;

                //     self.stow_groups1.extend(self.groups[drained_stow_new.group_len..cur_group_len].iter().map(|x|TempGroup{
                //         parent: x.parent-group_ind_offset
                //         , ..x.clone()
                //     }));

                //     // self.stow_groups.extend(self.groups[drained_stow_new.group_len..cur_group_len].iter().map(|x|{
                //     //     let mut g=TempGroup{
                //     //         parent: x.parent
                //     //         -group_ind_offset
                //     //         , ..x.clone()
                //     //     };

                //     //     // if g.trim {g.tokens.trim2();}
                //     //     g
                //     // }));
                // }

                //
                // hist_stow.success_val=Some(TempHistStowVal {
                //     grammar: drained_hist_new2.grammar.clone(),
                //     tokens_after: cur.tokens,
                //     stow_groups_end: self.hist_stows_groups.len(),
                //     // stow_prevs_end: self.hist_stows_prevs.len(),
                //     // was:self.wases.get(cur.was_ind).cloned(),
                //     was: //self.wases[last.was_ind..].last().m
                //     if last.was_ind!=self.wases.len() {
                //         TempHistStowWas::Was(self.wases.last().cloned().unwrap())
                //     } else if cur.grammar.is_primtive() {
                //         TempHistStowWas::Primitive
                //     } else {
                //         TempHistStowWas::None
                //     },
                // });

                hist_stow.success=Some(TempStowSuccess {
                    // grammar: drained_stow_new.grammar.clone(),
                    non_term:drained_stow_new.non_term.clone(),
                    tokens_after: cur_tokens.clone(),
                    // stow_groups_end: self.stow_groups1.len(),
                    // stow_prevs_end: self.hist_stows_prevs.len(),
                    // was:self.wases.get(cur.was_ind).cloned(),
                    was: //self.wases[last.was_ind..].last().m
                    if last.was_ind!=self.wases.len() {
                        TempStowWas::Was(self.wases.last().cloned().unwrap())
                    } else if let GrammarNode::Primitive(..)=cur_grammar {
                        TempStowWas::Primitive
                    } else {
                        TempStowWas::None
                    },
                    // trim1:drained_stow_new.trim,
                    trim2:drained_stow_new.trim2,
                    group_len2:self.groups2.len(), //cur_group_len2,
                });
            }


            // self.hist_news.truncate(last.stow_new_len);
        } else {
            // self.hist_news.truncate(last.stow_new_len);
        }

        //
        self.stow_news.truncate(last.stow_new_len);



        //

        let stow_len=last.stow_len;

        // if let Some(new_last_stow)=self.stows[.. last.stow_len].last() {

        //     //not really necessary, but makes things more clear for debugging
        //     let groups_len2=if let Some(stow_success)=&hist_stow.success {
        //         stow_success.group_len2
        //     } else {
        //         hist_stow.stow_groups_start
        //         a
        //     };

        //     self.groups2.truncate(groups_len2);
        // }

        self.hist_stows_truncate(stow_len);

        // //

        // // last.stow_len=self.hist_stows_elements.len();

    }

    // fn hist_fails_push(&mut self,cur:&Work<'g,NT,P,GR,TS>) -> usize {
    //     if cur.from_user
    //         && ( !cur.first || cur.hist_fails_len==0
    //     ) {
    //         //
    //         if self.hist_fails.len() < cur.hist_fails_len+1 {
    //             if self.hist_fails.len() != cur.hist_fails_len {panic!("");}

    //             //
    //             self.hist_fails.push(Default::default());
    //         }

    //         //
    //         self.hist_fails[cur.hist_fails_len].grammers.clear();

    //         //
    //         cur.hist_fails_len+1
    //     } else {
    //         cur.hist_fails_len
    //     }

    //     //

    // }
    fn hist_stows_push(&mut self,cur:&Work<'g,NT,P,GR,TS>) -> usize {
        if self.stow_disable {return 0;}
        if cur.user //so not an added OR for rest,
            && ( !cur.first || //not part of current OR, eg: or(A, and(B,or(C,D))) A in dif OR stk than C,D
            // self.hist_stows_stk.is_empty()
            cur.stow_len==0 //init first, for if all part of same OR stk, eg: or(A,or(B,C))
            //if not need to init first, then it just reuses existing one
        ) //add current/initial OR
            // && (!self.hist_non_term_only ||)
        {
            if self.debug {
                println!("------ hist_stows_push ind={}", self.stows.len());
            }

            //
            self.stows.push(TempStow {
                // stow_groups_start: self.stow_groups1.len(),
                // success_val: None,
                // // stow_prevs_start: self.hist_stows_prevs.len(),
                // fail_val:None,
                // // fail_vals:Default::default(),


                success:None,
                fail:None,
                tokens_start_ind:cur.tokens.inds2().start,
            });

            if self.stows.len()!=cur.stow_len+1 {
                panic!("");
            }

        }

        self.stows.len()
    }


    fn hist_news_add(&mut self,cur:&Work<'g,NT,P,GR,TS>) -> usize {
        if self.stow_disable {return 0;}
        let GrammarNode::NonTerm(non_term)=cur.grammar else {panic!("");};
        // return self.hist_news.len();
        //
        // let GrammarNode::Stow(g, )=cur.grammar else{panic!("");};

        //
        if
            // // cur.from_user
            // // && (!self.hist_non_term_only || cur.grammar.is_non_term())
            // // // // && (cur.grammar.is_primtive() || cur.grammar.is_non_term())
            // // // && cur.grammar.is_non_term() //should only do nonterms?

            // // &&
            // cur.grammar.is_non_term() &&
            // // cur.grammar.is_stow() &&
            cur.first //no longer using prevs, only stows/fails
        { //ignore grammars added by walker
            // let grammar=if  let GrammarNode::Stow(g, )=cur.grammar {g.clone()}else{cur.grammar};
            self.stow_news.push(TempStowNew {
                // grammar:cur.grammar,
                non_term:non_term.clone(),
                tokens_start: cur.tokens.clone(),
                // group_ind: cur.group_ind,
                // group_len:cur.group_len,
                group_new_len2:cur.group_new_len2,
                // is_first:cur.first
                    // &&cur.and_first
                // ,
                stow_len:cur.stow_len,
                // hist_fails_len:cur.hist_fails_len,
                // trim:false,
                trim2:false,
            });

            return self.stow_news.len();
        }

        cur.stow_new_len

        // self.hist_news.len()
    }

    fn hist_stows_truncate(&mut self,stow_len:usize) {
        if self.stow_disable {return;}
        //
        if self.debug {
            if self.stows.len() != stow_len {
                println!("------ hist_stows_truncate {}=>{}", self.stows.len(), stow_len);
            }
        }

        //
        self.stows.truncate(stow_len);

        //
        // if let Some(hist_stow)=self.stows.last() {
        //     // let (groups_len,prevs_len)=if let Some(hist_stow_val)= &hist_stow.val {
        //     //     (hist_stow_val.stow_groups_end,hist_stow_val.stow_prevs_end)
        //     // } else {
        //     //     (hist_stow.stow_groups_start,hist_stow.stow_prevs_start)
        //     // };
        //     // let groups_len=if let Some(stow_success)=&hist_stow.success {
        //     //     stow_success.stow_groups_end
        //     // } else {
        //     //     hist_stow.stow_groups_start
        //     // };
        //     // let groups_len=if let Some(hist_stow_val)= &hist_stow.success_val {
        //     //     hist_stow_val.stow_groups_end
        //     // } else {
        //     //     hist_stow.stow_groups_start
        //     // };

        //     // self.stow_groups1.truncate(groups_len);
        //     // self.hist_stows_prevs.truncate(prevs_len);

        //     // //not really necessary, but makes things more clear for debugging
        //     // let groups_len2=if let Some(stow_success)=&hist_stow.success {
        //     //     stow_success.group_len2
        //     // } else {
        //     //     hist_stow.stow_groups_start
        //     //     a
        //     // };

        //     // self.groups2.truncate(groups_len2);
        // }
    }

    // fn step_truncates(&mut self,cur :&Work<'g,NT,P,GR,TS>) {
    //     //should move all these to run on success/fails of prims/prev/always/take

    //     // self.groups.truncate(cur.group_len);
    //     // self.hist_news.truncate(cur.stow_new_len);

    //     // self.hist_stows_stk.truncate(cur.hist_stows_stk_len);
    //     // self.hist_ends_stk.truncate(cur.hist_ends_stk_len);

    //     // self.hist_stows_elements.truncate(cur.stow_len);

    //     //
    //     // self.hist_prevs.truncate(cur.hist_prevs_len);

    // }

    fn group_set_trim2(&mut self,

        // cur :&Work<'g,NT,P,GR,TS>,
        cur_group_new_len2 : usize,

        // cur_group_ind:usize,
        before_tokens:TS,
        trim:bool,
    ) {

        // let before_tokens=cur.tokens.clone();

        for (_i,stow_new) in self.stow_news.iter_mut().enumerate().rev() {
            if stow_new.tokens_start.inds2().start!=before_tokens.inds2().start {
                break;
            }

            // println!("{i}: stow_new.group_new_len2={}, cur.group_new_len2={}",stow_new.group_new_len2,cur.group_new_len2);

            assert!(stow_new.group_new_len2<=cur_group_new_len2);

            if stow_new.group_new_len2!=cur_group_new_len2 {
                break;
            }

            stow_new.trim2=trim;

        //         // && stow_new.group_len>cur_group_ind
        //         && stow_new.group_new_len2>cur.group_new_len2
        //     {
        //
        //     } else {
        //         break;
        //     }
        }

        // //
        if cur_group_new_len2!=0 //1 //cur_group_ind!=0 //group_new_len==1 is the root
        {
            let group_new2=self.group_news2.last_mut().unwrap();

            if group_new2.tokens.inds2().start==before_tokens.inds2().start {
                group_new2.trim=trim; //may change multiple times as Ands fail
            }
        }


    }

    fn groups_on_success2(&mut self,
        // // cur_group_ind:usize,
        // // cur_group_len:usize,
        // // cur :&Work<'g,NT,P,GR,TS>,
        // cur_group_len2:usize,
        cur_group_new_len2:usize,
        cur_tokens:TS,
        // before_tokens : Option<TS>,
        // cur_group_ind:usize,
        // cur_primitives:TokenIterContainer<'t>,
    ) {
        let Some(last)=self.stk.last_mut() else {return;};

        let drained_group_news=self.group_news2.drain(last.group_new_len2..cur_group_new_len2);

        // self.groups2.truncate(cur_group_len2);
        self.groups2.extend(drained_group_news.rev().map(|x|{
            // let mut tokens=x.tokens;
            // tokens.truncate2(tokens.len2()-cur_tokens.len2());

            // // tokens=0..10, len=10
            // // cur_tokens=6..10, len=4
            // // group_tokens=0..6, len=6

            let tokens=x.tokens.clone().take2(x.tokens.len2()-cur_tokens.len2()).unwrap(); //truncate2
            // println!("===gooo {:?} :: {:?} :: {tokens:?} :: {}, {}",x.name,x.tokens,tokens.len2(),cur_tokens.len2());
            // group.tokens.truncate2(group.tokens.len2()-cur_tokens.len2());

            TempGroup2 {
                name: x.name,
                tokens,
                trim:x.trim,
                group_len2:x.group_len2,
            }
        }));


        last.group_len2=self.groups2.len();
    }

    fn groups_on_fail2(&mut self,) {
        let Some(last)=self.stk.last() else {panic!("");};

        self.group_news2.truncate(last.group_new_len2);
        // self.groups2.truncate(last.group_len2); //truncated before groups added now

        let stow_group_len=if last.stow_len!=0 {
            self.stows.get(last.stow_len-1)
                .and_then(|x|x.success.as_ref())
                .map(|x|x.group_len2)
        }else{None};


        //
        // let new_group_len2= if last.first {
        //     last.group_len2
        // } else {
        //     let new_group_len2=stow_group_len.unwrap_or(last.group_len2);
        //     let new_group_len2=new_group_len2.max(last.group_len2);
        //     new_group_len2
        // };

        //
        let new_group_len2=stow_group_len.unwrap_or(last.group_len2);
        let new_group_len2=new_group_len2.max(last.group_len2);

        //
        if self.debug {

            let all_groups2a=self.groups2[0 .. new_group_len2].iter().enumerate()
                    .map(|(i,x)|format!("g{i}:pgl:{}:{:?}",x.group_len2,x.name))
                    .collect::<Vec<_>>().join(", ");
            let all_groups2b=self.groups2[new_group_len2 ..].iter().enumerate()
                    .map(|(i,x)|format!("g{i}:pgl:{}:{:?}",x.group_len2,x.name))
                    .collect::<Vec<_>>().join(", ");
            println!("-------- groups_truncate_fail [{all_groups2a}] :: [{all_groups2b}]");
        }

        self.groups2.truncate(new_group_len2);

        // self.groups2.truncate(last.group_len2);

    }


    // fn group_set_trim(&mut self,

    //     // primitive:Option<&P>,
    //     cur_group_ind:usize,
    //     before_tokens:TS,
    //     trim:bool,
    // ) {
    //     // 1 < 1 ==false
    //     // 1 >= 1==true
    //     // let Some(last)=self.stk.last_mut() else {return;};

    //     for (_i,stow_new) in self.stow_news.iter_mut().enumerate().rev() {
    //         if stow_new.tokens_start.inds2().start==before_tokens.inds2().start
    //         {

    //             // println!("here({}):{i}: stow_new.group_len={}, cur_group_ind={cur_group_ind}",
    //             //     stow_new.group_len>cur_group_ind,
    //             //     stow_new.group_len,);
    //         }

    //         //should on be trimming for the first group
    //         //  but for stow_news, should be doing for all (with same token start)
    //         //    as only one stow_new kept for stows


    //         //has to be
    //         // println!("{i}: {cur_group_ind} >= {}",stow_new.group_len,);
    //         // assert!( cur_group_ind >=stow_new.group_len );

    //         //
    //         if stow_new.tokens_start.inds2().start!=before_tokens.inds2().start {
    //             break;
    //         }


    //         //need to check if cur primitive is not in a group that is in the stow_new
    //         //  as only want to trim the group, and not a group the future stow might be in

    //         //if cur_group_ind==stow_new.group_len then

    //         assert!(stow_new.group_len <= self.groups.len());
    //         assert!(cur_group_ind < self.groups.len());

    //         //

    //         if cur_group_ind >= stow_new.group_len {
    //             break;
    //         }



    //         //
    //         stow_new.trim=trim;

    //         // //
    //         // if stow_new.group_len == self.groups.len() {
    //         //     if stow_new.group_len==cur_group_ind {
    //         //         stow_new.trim=trim;
    //         //     } else {
    //         //         break;
    //         //     }
    //         // } else {
    //         //     if stow_new.group_len>=cur_group_ind {
    //         //         stow_new.trim=trim;
    //         //     } else {
    //         //         break;
    //         //     }
    //         // }

    //         // //
    //         // if stow_new.group_len==cur_group_ind { //
    //         //     break;
    //         // }

    //         // if stow_new.tokens_start.inds2().start==before_tokens.inds2().start
    //         //     && stow_new.group_len>cur_group_ind //check stow new was added after cur_group_ind
    //         //     // && stow_new.group_len!=cur_group_ind
    //         //     // // && cur_group_ind<stow_new.group_len // check cur_group_ind was before stow new
    //         // {

    //         //     stow_new.trim=trim;
    //         // } else {
    //         //     break;
    //         // }
    //     }

    //     //
    //     // if true {
    //     if cur_group_ind!=0 {
    //         let group=&mut self.groups[cur_group_ind];

    //         if group.tokens.inds2().start==before_tokens.inds2().start {
    //             group.trim=trim; //may change multiple times as Ands fail
    //         }
    //     }
    //     // } else {
    //     //     let mut g=cur_group_ind;

    //     //     //
    //     //     while g!=0 {
    //     //         let group=&mut self.groups[g];

    //     //         if group.tokens.inds2().start==before_tokens.inds2().start {
    //     //             group.trim=trim; //may change multiple times as And's fail
    //     //         } else {
    //     //             break;
    //     //         }

    //     //         g=group.parent;
    //     //     }
    //     // }

    //     //




    // }

    // fn groups_on_success(&mut self,
    //     cur_group_ind:usize,
    //     cur_group_len:usize,
    //     cur_tokens:TS,
    //     // cur :&Work<'g,NT,P,GR,TS>,
    //     // before_tokens : Option<TS>,
    //     // cur_group_ind:usize,
    //     // cur_primitives:TokenIterContainer<'t>,
    // ) {
    //     let Some(last)=self.stk.last_mut() else {return;};

    //     //


    //     // if cur.trim {
    //     //     if last.group_len!=cur.group_len { //cur group len is greater
    //     //         let group=&mut self.groups[cur.group_ind];

    //     //         if let Some(before_tokens)=before_tokens {

    //     //         }
    //     //         group.tokens.trim2();
    //     //         last.trim=false; //not necessary?
    //     //     } else { //no group being submitted to trim
    //     //         last.trim=true;
    //     //     }
    //     // }

    //     //
    //     // if cur_group_ind!=0 && cur_group_ind!=last.group_ind { //on group close
    //     //     let group=&mut self.groups[cur_group_ind];

    //     //     if group.trim {
    //     //         group.tokens.trim2();

    //     //     }
    //     // }

    //     //
    //     last.group_len=cur_group_len;

    //     //
    //     // if self.debug {
    //     //     println!("==do_groups_primitives_clamp: cur_group_ind={}, last.group_ind={}",cur.group_ind,last.group_ind);
    //     // }


    //     //clamp groups tokens (for groups that have ended)
    //     let mut g=cur_group_ind;

    //     //
    //     while g>last.group_ind {
    //         let group=&mut self.groups[g];

    //         // group.tokens.truncate2(group.tokens.len2()-cur_tokens.len2());

    //         group.tokens=group.tokens.clone().take2(group.tokens.len2()-cur_tokens.len2()).unwrap();

    //         g=group.parent;
    //     }

    //     //
    //     self.groups.truncate(last.group_len); //why? //same as cur.group_len, then should use that

    // }

    // fn groups_on_fail(&mut self,) {
    //     let Some(last)=self.stk.last() else {panic!("");};

    //     self.groups.truncate(last.group_len);
    // }

    // fn do_non_term_visiteds(&mut self,
    //     t:&'g str,
    //     cur_primitives:TokenIterContainer<'t>,
    //     cur_visiteds: HashSet<(&'g str, usize)>,
    // ) -> Result<HashSet<(&'g str, usize)>,GrammarWalkError<'g,NT>> {
    //     //
    //     if !self.non_term_recursive_check { return  Ok(Default::default()); }

    //     //
    //     let v=(t,cur_primitives.inds2().start);

    //     //
    //     if cur_visiteds.contains(&v) { return Err(GrammarWalkError::RecursiveNonTerm(t)); }

    //     //
    //     let mut visiteds=cur_visiteds;
    //     visiteds.insert(v);

    //     //
    //     Ok(visiteds)
    // }

    fn new_group2(&mut self,cur:&Work<'g,NT,P,GR,TS>) -> usize {
        let GrammarNode::Group(_,name)=cur.grammar else {panic!("");};
        let tokens=cur.tokens.clone();

        self.group_news2.push(TempGroupNew2 { name:name.clone(), tokens, trim:false, group_len2: cur.group_len2 });

        self.group_news2.len()
    }
    // fn new_group(&mut self,cur:&Work<'g,NT,P,GR,TS>) -> (usize,usize) {
    //     let GrammarNode::Group(_,name)=cur.grammar else {panic!("");};
    //     let parent=cur.group_ind;
    //     let tokens=cur.tokens.clone();

    //     let new_group_ind=self.groups.len();
    //     self.groups.push(TempGroup { name:Some(name.clone()), parent, tokens, trim:false,});
    //     (new_group_ind,self.groups.len())
    // }

    fn update_tokens(&mut self,
        // cur:&Work<'g,NT,P,GR,TS>,
        tokens:TS,
        set_last_tokens:bool,
    ) {
        if self.stk.is_empty() {
            self.tokens_remaining=tokens.clone();
        } else if set_last_tokens {
            let Some(last)=self.stk.last_mut() else {panic!("");};
            last.tokens=tokens.clone();
        }

        if tokens.inds2().start > self.tokens_furthest.inds2().start {
            self.tokens_furthest=tokens.clone();
        }
    }

    fn handle_exit_last_many(&mut self,cur:&Work<'g,NT,P,GR,TS>) { //if not parsing anything, exit the many
        let Some(last)=self.stk.last_mut() else {return;};
        if let GrammarNode::Many(..)=last.grammar {} else {return;}

        if // !last.grammar.is_many() ||
            last.tokens.len2()!=cur.tokens.len2() {return;}

        last.grammar=&GrammarNode::Always; //self.always.clone();
    }


    pub fn remaining_tokens(&self) -> TS {

        //
        if self.expects2.is_empty() {
            // println!("-- here1");
            let mut t=self.tokens_remaining.clone();
            t.trim2();

            if
                t.len2()==0
                // t.is_empty2()
            {
                t
            } else {
                self.tokens_remaining.clone()
            }
        // } else if self.expect_token_start2.is_empty2() {
        //     // println!("-- here2");
        //     self.expect_token_start2.clone()
        } else {
            // println!("-- here3");
            self.expect_token_start2.clone()
            // self.expect_token_start2.first().ok()
            //     // .or_else(||self.tokens_remaining.first().ok())
            //     .and_then(|x|x.prevs().rev().find(|x|!x.is_eol()))
            //     .map(|x|x.end_loc())
            //     // .map(|x|x.start_loc())
            //     .unwrap_or(self.tokens_remaining.start_loc())


        }


    }


    pub fn expects_string(&self) -> String {

        self.expecteds_string2()
    }


    fn expecteds_string2(&self) -> String {
        self.expects2.iter().rev().map(|x|{
            // format!("({}, {:?})",
                x.expect_type.to_string()
            //     ,x.tokens_start,
            // )

        }).collect::<Vec<_>>().join(", ")
    }


    //
    // fn trim_groups(&mut self) {
    //     for g in &mut self.groups {
    //         if g.trim {
    //             g.tokens.trim2();
    //         }
    //     }
    //     for (i,g) in self.groups.iter_mut().enumerate() {
    //         if i!=0 && g.trim {
    //             g.tokens.trim2();
    //         }
    //     }
    // }


    // fn get_walk_in_betweens(&self, groups_out:Vec<WalkGroup<GR,TS>>) -> Vec<WalkGroup<GR,TS>> {

    //     let mut groups_out2=vec![WalkGroup{
    //         name: groups_out[0].name.clone(),
    //         children: 0..0,
    //         tokens: groups_out[0].tokens.clone(),
    //         // parent:None,
    //     }];

    //     {
    //         let mut stk=vec![(0,0)]; //old_group_ind, new_group_ind

    //         while let Some((gind,gind_new))=stk.pop() {
    //             let g=&groups_out[gind];
    //             let group_outs2_start=groups_out2.len();
    //             // for cind in g.children.clone() {

    //             // }

    //             let mut cur_tokens = g.tokens.clone();
    //             // println!("\n0gname={:?}",g.name);
    //             // println!("\n0cur_tokens={cur_tokens:?}");

    //             let mut children_new_inds=Vec::new();

    //             for cind in g.children.clone()
    //             {
    //                 let child_group=&groups_out[cind];
    //                 let child_tokens=child_group.tokens.clone();
    //                 // println!("1gind={gind}, cind={cind}, child_tokens={} cur_tokens={} cname={:?}",child_tokens.inds2().start,cur_tokens.inds2().start,child_group.name);
    //                 // println!("1cur_tokens={cur_tokens:?}");
    //                 // println!("1child_tokens={child_tokens:?}");

    //                 let between_tokens_len=child_tokens.inds2().start-cur_tokens.inds2().start;

    //                 if between_tokens_len!=0 {
    //                     // let mut between_tokens=cur_tokens.clone();
    //                     // between_tokens.truncate2(between_tokens_len);

    //                     let between_tokens=cur_tokens.clone().take2(between_tokens_len).unwrap();
    //                     groups_out2.push(WalkGroup {
    //                         name: None, children: 0..0, tokens: between_tokens,
    //                         // parent: Some(gind_new),
    //                     });
    //                 }

    //                 children_new_inds.push((cind,groups_out2.len()));

    //                 groups_out2.push(WalkGroup {
    //                     name: child_group.name.clone(),
    //                     children: 0..0,
    //                     tokens: child_group.tokens.clone(),
    //                     // parent: Some(gind_new),
    //                 });

    //                 // // cur_tokens.take2(between_tokens_len+child_tokens.len2());
    //                 // cur_tokens.eat2(child_tokens.inds2().end-cur_tokens.clone().inds2().start);
    //                 // // cur_tokens.take(n)
    //                 cur_tokens.take2(child_tokens.inds2().end-cur_tokens.clone().inds2().start).unwrap();
    //             }

    //             if cur_tokens.len2()!=0 &&g.children.len()!=0 {
    //                 groups_out2.push(WalkGroup {
    //                     name: None, children: 0..0, tokens: cur_tokens,
    //                     // parent: Some(gind_new),
    //                 });
    //             }


    //             stk.extend(children_new_inds.into_iter().rev());
    //             {
    //                 let group_outs2_end=groups_out2.len();
    //                 let gnew=&mut groups_out2[gind_new];
    //                 gnew.children=group_outs2_start..group_outs2_end;

    //             }
    //         }
    //     }

    //     groups_out2
    // }
    //
    pub fn get_walk2(&self,
            // in_betweens:bool
        ) -> Walk<GR,TS> {
        //
        let mut groups_out: Vec<WalkGroup<GR,TS>>=Vec::new();//vec![WalkGroup{ name: "", children: 0..0, tokens: todo!() }];

        //
        let mut parent_stk: Vec<(usize, usize)>= Vec::new();
        let mut parents: Vec<usize> = Vec::new();


        // parents.resize(self.groups2.len(), self.groups2.len()-1); //all but last(root) is changed
        parents.resize(self.groups2.len(), 0); //no root
        // *parents.last_mut().unwrap()=self.groups2.len()-1; //root_ind
        //
        // println!("===parents:");
        for (i,temp_group) in self.groups2.iter().enumerate().rev() {
            // println!("\t{i}:{:?},",temp_group.name,);
            // let (last_parent_ind, last_group_len)=parent_stk.last().cloned();

            //
            // while let Some((last_parent_ind,last_group_len))=parent_stk.last().cloned().filter(|&(_last_parent_ind,last_group_len)|temp_group.group_len2<last_group_len)
            // {}

            //remove
            while let Some((_last_parent_ind,last_group_len))=parent_stk.last().cloned()
            // loop
            {
                // if i+1!=self.groups2.len() {
                // let (last_parent_ind,last_group_len)=parent_stk.last().cloned().unwrap_or_else(||(self.groups2.len(),0));
                // println!("\t\tlast_parent_ind={last_parent_ind}, last_group_len={last_group_len}, parent_stk={parent_stk:?}",);

                // parents[i]=last_parent_ind;//+1; //+1 so root's parent is 0, rest is +1
                // println!("\t\tparents={:?}",parents[i..].iter().enumerate().map(|(ii,p)|format!("{}:p{p}",i+ii)).collect::<Vec<_>>().join(", "));


                // println!("{} {}",temp_group.group_len2,last_group_len);
                // assert!(temp_group.group_len2<=last_group_len);

                // if parent_stk.is_empty() {
                //     println!("\t\tparent_stk.is_empty");
                //     break;
                // }

                // println!("\t\ti({i})<last_group_len({last_group_len})", );

                // if i>=last_group_len  {
                //     break;
                // }

                if temp_group.group_len2>=last_group_len { //i>=last_group_len
                    break;
                }

                //i<last_group_len
                //temp_group.group_len2<=last_group_len
                //temp_group.group_len2<last_group_len

                // if i<last_group_len || temp_group.group_len2==last_group_len {

                // if temp_group.group_len2<last_group_len { //i<last_group_len

                    // let pop=
                    parent_stk.pop().unwrap();

                    // println!("\t\t\tpop={pop:?}");
                // }
                // } else {break;}
            }


            //set parent
            let (last_parent_ind,last_group_len)=parent_stk.last().cloned().unwrap_or_else(||(self.groups2.len(),0));
            // println!("\t\tlast_parent_ind={last_parent_ind}, last_group_len={last_group_len}, parent_stk={parent_stk:?}",);

            parents[i]=last_parent_ind;//+1; //+1 so root's parent is 0, rest is +1
            // println!("\t\tparents={:?}",parents[i..].iter().enumerate().map(|(ii,p)|format!("{}:p{p}",i+ii)).collect::<Vec<_>>().join(", "));

            //pop so can be replaced with cur
            if temp_group.group_len2==last_group_len {
                // println!("\t\ttemp_group.group_len2({})==last_group_len({last_group_len})", temp_group.group_len2, );

                // let pop=
                parent_stk.pop();

                // println!("\t\t\tpop={pop:?}");
            }

            //
            parent_stk.push((i,temp_group.group_len2));
            // println!("\t\tpush={:?}",(i,temp_group.group_len2));



        }

        // println!("g2 {:?}",self.groups2.iter().enumerate().map(|(i,g)|format!("{i}: {}",g.group_len2)).collect::<Vec<_>>().join(", "));
        // println!("g3parents {:?}",parents.iter().enumerate().map(|(i,p)|format!("{i}:p{p}")).collect::<Vec<_>>().join(", "));

        //
        let mut groups3:Vec<usize>=Vec::new();// (0..self.groups2.len()+1).collect();
        // groups3.push(self.groups2.len());
        groups3.extend(0..self.groups2.len());

        //sort groups to breadth first
        groups3 //[1..]
            .sort_by(|&g1,&g2|{
            let p1=parents[g1];
            let p2=parents[g2];

            match p1.cmp(&p2).reverse() {
                std::cmp::Ordering::Equal => g1.cmp(&g2),
                x=>x,
            }
        });


        //
        // let ind_map: Vec<usize> = groups3.iter().enumerate().map(|(i,g)).collect();

        //
        let mut ind_map: Vec<usize> = Vec::new();
        ind_map.resize(self.groups2.len(), Default::default());

        for (i,&g) in groups3
            // [1..]
            .iter().enumerate() {
            ind_map[g]=i;
        }

        // println!("--");
        // for (i,g) in self.groups2.iter().enumerate() {
        //     println!("{i}: gl={} : {:?} {:?}",g.group_len2,g.name,g.tokens);
        // }
        // println!("--");
        // for (i,&g) in groups3.iter().enumerate() {
        //     let pg=parents[g];
        //     let pi=ind_map.get(pg).map(|x|format!("{x}")).unwrap_or_else(||"_".to_string());
        //     println!("{i}: pi={pi}, g={g}, p={pg} : {:?} {:?}",self.groups2[g].name,self.groups2[g].tokens);
        // }
        //
                //
        groups_out.push(WalkGroup {
            name: None,
            children: 0..0, //if self.groups2.is_empty(){0..0}else{1..self.groups2.len()},
            tokens:self.top_tokens.clone(),
            // parent:None,
        });

        //
        for (i,&g) in groups3.iter().enumerate() {

            //
            let (tokens,name)={
                let gg=&self.groups2[g];
                let mut tokens=gg.tokens.clone();
                if gg.trim {tokens.trim2();}
                (tokens,Some(gg.name.clone()))
            };


            //
            let pg=parents[g];

            let pj=if pg==self.groups2.len() {0} else {
                let pi=ind_map.get(pg).cloned().unwrap();
                pi+1
            };

            //
            groups_out.push(WalkGroup {
                name, tokens, children: 0..0,
                // parent:Some(pj),
            });

            //
            let j=i+1;

            //
            let c= &mut groups_out[pj].children;

            if c.start==0 {c.start=j;}
            c.start=c.start.min(j);
            c.end=c.end.max(j+1);
        }

        // //insert groups for ungrouped tokens
        // let groups_out = if in_betweens {
        //     self.get_walk_in_betweens(groups_out)
        // } else {
        //     groups_out
        // };

        //
        Walk{ groups: groups_out }

    }

    pub fn get_walk3(&self) -> Walk<GR, TS> {
        let n = self.groups2.len();

        // 1. Resolve parent index for each group (n = virtual root)
        let mut parent_stk: Vec<(usize, usize)> = Vec::new();
        let mut parents = vec![0usize; n];

        for (i, temp_group) in self.groups2.iter().enumerate().rev() {
            while let Some(&(_last_parent_ind, last_group_len)) = parent_stk.last() {
                if temp_group.group_len2 >= last_group_len {
                    break;
                }
                parent_stk.pop();
            }

            let (last_parent_ind, last_group_len) = parent_stk.last().copied().unwrap_or((n, 0));
            parents[i] = last_parent_ind;

            if temp_group.group_len2 == last_group_len {
                parent_stk.pop();
            }

            parent_stk.push((i, temp_group.group_len2));
        }

        // 2. Count direct children per parent (index `n` is the root)
        let mut child_counts = vec![0usize; n + 1];
        for &p in &parents {
            child_counts[p] += 1;
        }

        // 3. Reverse prefix sum to assign contiguous breadth-first ranges
        // Note: in your original sort, `p1.cmp(&p2).reverse()` puts larger parent
        // indices first (root `n` first, then `n-1`, ..., down to `0`).
        let mut offsets = vec![0usize; n + 1];
        let mut cur = 1; // index 0 in groups_out is reserved for the root
        for p in (0..=n).rev() {
            offsets[p] = cur;
            cur += child_counts[p];
        }

        // 4. Pre-fill groups_out and scatter elements directly into final positions
        let mut groups_out: Vec<WalkGroup<GR, TS>> = Vec::with_capacity(n + 1);
        groups_out.push(WalkGroup {
            name: None,
            children: 1..(1 + child_counts[n]),
            tokens: self.top_tokens.clone(),
        });
        // Placeholder resize (or use MaybeUninit if avoiding clone/default)
        groups_out.resize_with(n + 1, || WalkGroup {
            name: None,
            children: 0..0,
            tokens: self.top_tokens.clone(),
        });

        // Forward pass `0..n` preserves ascending `g1.cmp(&g2)` tie-breaker order
        for (i, gg) in self.groups2.iter().enumerate() {
            let p = parents[i];
            let dest = offsets[p];
            offsets[p] += 1;

            let mut tokens = gg.tokens.clone();
            if gg.trim {
                tokens.trim2();
            }

            // Since `i` will later act as parent `p = i`, its children will sit at:
            // initial `offsets[i]` .. initial `offsets[i] + child_counts[i]`.
            // Because `i < p`, `offsets[i]` hasn't been incremented yet!
            let c_start = offsets[i];
            let c_end = c_start + child_counts[i];

            groups_out[dest] = WalkGroup {
                name: Some(gg.name.clone()),
                children: c_start..c_end,
                tokens,
            };
        }

        Walk { groups: groups_out }
    }

    // //
    // pub fn get_walk1(&self,
    //     // in_betweens:bool
    // ) -> Walk<GR,TS> {
    //     //
    //     let mut groups_out: Vec<WalkGroup<GR,TS>>=Vec::new();//vec![WalkGroup{ name: "", children: 0..0, tokens: todo!() }];


    //     //
    //     // let group_infos=&self.groups;

    //     //
    //     let mut group_infos2 = self.groups.iter().enumerate()
    //         .map(|(i,g)|(i,g.parent,))
    //         .collect::<Vec<_>>(); //(grouo_ind,parent_ind,child_num)

    //     //sort groups to breadth first
    //     group_infos2[1..].sort_by(|&(g1,p1,),&(g2,p2,)|{
    //         match p1.cmp(&p2) {
    //             std::cmp::Ordering::Equal => g1.cmp(&g2),
    //             x=>x,
    //         }
    //     });

    //     //
    //     // if self.debug {
    //     //     println!("groups2 {:?}",group_infos2.iter().enumerate().collect::<Vec<_>>());

    //     //         //
    //     //         for (i,&(g,p,)) in group_infos2.iter().enumerate() {
    //     //             //
    //     //             let group_infos=&self.groups;

    //     //             //
    //     //             println!("\t{i}: g{g}, p{p}, {:?}, {:?}, {:?}",group_infos[g].name,group_infos[g].tokens.inds2(),group_infos[g].tokens);
    //     //         }
    //     // }

    //     //
    //     // let mut csum=1;
    //     let ind_map: HashMap<usize, usize> = HashMap::from_iter(group_infos2.iter().enumerate().map(|(i,&(g,_p,))|(g,i)));

    //     //
    //     for (i,&(gind,p,)) in group_infos2.iter().enumerate() {
    //         //
    //         let group_infos=&self.groups;

    //         //
    //         let g=&group_infos[gind];

    //         //
    //         let mut tokens=g.tokens.clone();

    //         if g.trim {
    //             tokens.trim2();
    //         }

    //         //
    //         let pind=ind_map.get(&p).cloned();

    //         //
    //         groups_out.push(WalkGroup { name: g.name.clone(),
    //             children: 0..0, // csum..csum+c
    //             tokens, //: g.tokens.clone(),
    //             // parent:pind,
    //         });

    //         //
    //         if i!=0 { //as root's parent is 0, ie itself, which is incorrect
    //             let pind=ind_map.get(&p).cloned().unwrap();
    //             let c= &mut groups_out[pind].children;
    //             if c.start==0 {c.start=i;}
    //             c.start=c.start.min(i);
    //             c.end=c.end.max(i+1);
    //         }
    //     }



    //     // //insert groups for ungrouped tokens
    //     // let groups_out = if in_betweens {
    //     //     self.get_walk_in_betweens(groups_out)
    //     // } else {
    //     //     groups_out
    //     // };

    //     //
    //     Walk{ groups: groups_out }
    // }

    //
    pub fn run(&mut self,start_non_term:NT,) -> Result<(),GrammarWalkError<'g,NT>> {
        //
        self.init(start_non_term)?;

        //
        let mut result: Result<(), GrammarWalkError<'g,NT>>=Ok(());

        //
        while let Some(cur)=self.stk.pop() {

           if let Err(e)=self.step(cur) {
            // println!("eee1 {e:?}");

                //
                if self.debug {
                    // let err_loc=self.last_loc();

                    // match e {
                    //     GrammarWalkError::RecursiveNonTerm(t) => {
                    //         println!("Recursive NonTerm {t:?}, At {}",self.tokens_remaining.start_loc());
                    //     }
                    //     GrammarWalkError::MissingNonTerm(t) => {
                    //         println!("Missing NonTerm {t:?}, At {}",self.tokens_remaining.start_loc());
                    //     }
                    //     GrammarWalkError::FailedParse => {

                    //         println!("Failed parse, At {}, expected {:?}",self.last_loc(),"self.expecteds_string()");
                    //     }
                    //     GrammarWalkError::Unfinished =>{}
                    // }
                }

                result=Err(e);
                // println!("bbbbb {result:?}");
                break;
           } else {
           }
        }

        //
        // if self.debug {
        //     println!("groups={:?}",self.groups);
        // }

        //trim eols
        self.tokens_remaining.trim2();

        //
        if !result.is_err() &&
            // !self.tokens_remaining.is_empty2()
            self.tokens_remaining.len2()!=0
        {
            if self.debug {
                // // println!("error, failed to parse all tokens {:?}",self.primitives_remaining);
                // println!("error, failed to parse all tokens, at {}",self.last_loc());
                // // println!("{:?}",self.expecteds); //self.expected.1 should be empty?
            }

            //
            // if self.expecteds.is_empty() {
            //     result=Err(GrammarWalkError::Unfinished);
            // } else
            {
                result=Err(GrammarWalkError::FailedParse);
                // println!("ccccc {result:?} {:?} {:?}",self.tokens_remaining,self.tokens_remaining.len2());
            }

            //need to store grammar that was traversed ...
        } else {
            if self.debug {
                println!("parsed ok");
            }
        }

        //
        if result.is_err() {

            self.expect_on_error2();
        }

        //
        // if self.use_expect1 && result.is_err() {
        //     if self.debug {
        //         println!("expects:");
        //         for (i,x) in self.expects1.iter().enumerate() {
        //             // println!("e {:?} || {:?} || {} => {} || {:?}",x.expected_type,x.tokens_start.inds2().start,x.tokens_start.loc(),x.tokens_start.last_loc(),x.tokens_start.inds());

        //             println!("    e{i}:p{}:t{} {:?} :: {:?}",
        //                 x.parent.map(|q|format!("{q}")).unwrap_or("_".to_string()),
        //                 x.tokens_start.inds2().start,
        //                 x.expect_type,
        //                 x.tokens_start,
        //             );

        //         }
        //     }


        // }

        //
        // if self.debug {
        //     println!("===a {}",self.tokens_remaining.is_empty());
        // }

        //
        // if self.debug {
        //     for (i,g) in self.groups.iter().enumerate() {
        //         println!("g{i}: {:?} {:?}",g.name,g.tokens);
        //     }
        // }

        // //
        // if self.debug {
        //     println!("top_primitives={:?}", self.top_tokens );
        // }

            // println!("aaaaaa {result:?}");
        //
        result
    }

    fn step(&mut self,cur:Work<'g,NT,P,GR,TS>) -> Result<(),GrammarWalkError<'g,NT>> {
        //
        // if self.debug {
        //     if self.groups.len() != cur.group_len {
        //         println!("--- groups dif len, groups.len={}, cur.group_len={}",self.groups.len(),cur.group_len);
        //     }
        //     // if self.hist_stows_stk.len() != cur.hist_stows_stk_len {
        //     //     println!("--- or_stk dif len, or_stk.len={}, cur.or_stk_len={}",self.hist_stows_stk.len(),cur.hist_stows_stk_len);
        //     // }
        // }

        //
        // self.step_truncates(&cur);

        //
        self.step_count+=1;

        //
        if self.debug {

            {

                //
                let c=self.step_count;

                //
                let Work {
                    grammar, work_success_len: success_len, work_fail_len: fail_len, tokens,
                    // group_ind, group_len,
                    group_len2,group_new_len2,
                    // and_id,
                    grammar_ind,
                    first,
                    stow_new_len,
                    // hist_stows_stk_len,hist_ends_stk_len,
                    // hist_stows_ind,
                    stow_len,
                    // hist_stows_stk_len,
                    // hist_fails_len,
                    // hist_prevs_ind,
                    // hist_prevs_len,
                    // expected_news_len,expect_len,
                    // in_expect,
                    // expect_ind1,expect_len1,
                    expect_new_len2,expect_len2,
                    // was_start_ind,was_ind,was_len,
                    was_new_len,was_ind,
                    ..
                }=&cur;

                //
                let ps=tokens.inds2();
                // let all_groups1=self.groups.iter().enumerate()
                //     .map(|(i,x)|format!("g{i}:p{}:{}",x.parent,
                //         x.name.as_ref().map(|x|format!("{x:?}")).unwrap_or_else(||"".to_string())
                //     ))
                //     .collect::<Vec<_>>().join(", ");
                // let all_groups_len1=self.groups.len();


                let all_groups2_len=self.groups2.len();
                let all_group_news2_len=self.group_news2.len();
                let all_groups2=self.groups2.iter().enumerate()
                    .map(|(i,x)|format!("g{i}:pgl:{}:{:?}",x.group_len2,x.name))
                    .collect::<Vec<_>>();//.join(", ");

                let all_group_news2=self.group_news2.iter().enumerate().rev()
                    .map(|(i,x)|format!("g{i}:pgl:{}:{:?}",x.group_len2,x.name)).rev()
                    .collect::<Vec<_>>().join(", ");

                let stow_group_lens2=self.stows.iter().map(|s|s.success.as_ref().map(|ss|ss.group_len2)).collect::<Vec<_>>();

                let all_groups2b={
                    let mut all_groups3 = Vec::new();

                    let mut last_glen2=0;

                    for &glen2 in &stow_group_lens2 {
                        if let Some(glen2)=glen2 {
                            all_groups3.push(format!("[{}]",all_groups2[last_glen2..glen2].to_vec().join(", ")));
                            last_glen2=glen2;
                        } else {
                            all_groups3.push("[]".to_string());
                        }
                    }
                    all_groups3.join(", ")
                };

                let all_groups2=all_groups2.join(", ");

                let all_stow_group_lens2=self.stows.iter().map(|x|x.success.as_ref().map(|y|y.group_len2.to_string()).unwrap_or("_".to_string())).collect::<Vec<_>>().join(", ");

                // let grammar2= match grammar.as_ref() {
                //     GrammarNode::And(gs) => {
                //         format!("And({:?})",&gs[cur.grammar_ind..])
                //     }
                //     GrammarNode::Or(gs) => {
                //         format!("Or({:?})",&gs[cur.grammar_ind..])
                //     }
                //     _ => {
                //         format!("{grammar:?}")
                //     }
                // };

                //
                let grammar=match grammar {
                    GrammarNode::And(gs,  ) => {
                        format!("And({})", gs[*grammar_ind..].iter().map(|x|format!("{x:?}")).collect::<Vec<_>>().join(", "))
                        // Rc::new(GrammarNode::And(Box::from(&gs[*grammar_ind..]),))
                    }
                    GrammarNode::Or(gs, ) => {
                        format!("Or({})", gs[*grammar_ind..].iter().map(|x|format!("{x:?}")).collect::<Vec<_>>().join(", "))
                        // Rc::new(GrammarNode::Or(Box::from(&gs[*grammar_ind..]),))
                    }
                    _ => format!("{grammar:?}"),
                };

                //
                // if self.groups.len()+self.stow_groups1.len()!= 1 + self.groups2.len()+self.group_news2.len() {
                //     println!("-------- here2");
                // } else if self.groups.len()!= 1 + self.groups2.len()+self.group_news2.len() {
                //     println!("-------- here1");
                // }

                // let last_stow_groups_len=self.stows.last().and_then(|x|x.success.as_ref().map(|y|(x.stow_groups_start,y.stow_groups_end))).map(|z|z.1-z.0).unwrap_or(0);
                // if
                //     //self.groups.len()
                //     *group_len
                //     // +last_stow_groups_len
                //     != 1 +
                //     // self.groups2.len()
                //     *group_len2
                //     +
                //     // self.group_news2.len()
                //     *group_new_len2
                //     {
                //     println!("-------- here3");
                // }

                //
                println!("");
                println!("=>{c:4}: {grammar}, ps={ps:?}, success={success_len}, fail={fail_len}, first={first}",);

                if false {
                    println!("        all_groups2.len={all_groups2_len}, group_len2={group_len2}, all_group_news2.len={all_group_news2_len}, group_new_len2={group_new_len2}, ",);
                    println!("        gs2=[{all_groups2}]");
                    println!("        gsn2=[{all_group_news2}]");
                    println!("        gs2b=[{all_groups2b}]");
                    println!("        sgsl2=[{all_stow_group_lens2}]");


                    // for (i,g) in self.groups2.iter().enumerate() {
                    //     println!("            g{i}:{:?}, trim={} :: {:?}",g.name,g.trim,g.tokens.clone());
                    // }
                    // for (i,g) in self.group_news2.iter().enumerate().rev() {
                    //     println!("            gn{i}:{:?} :: {:?}",g.name,g.tokens.clone());
                    // }
                }
                if false {
                    // println!("        and_id={and_id}, groups.len={groups_len2}, group_ind={group_ind}, group_len={group_len}, gs={temp_groups:?}",);
                    // println!("        groups.len={all_groups_len1}, group_ind={group_ind}, group_len={group_len},",);
                    // println!("        gs1=[{all_groups1}]");

                    // for (i,g) in self.groups.iter().enumerate() {
                    //     println!("            {i}:{:?}, trim={}, tokens={:?}",g.name,g.trim,g.tokens);

                    // }

                    // println!("        first={is_first}, stow_new_len={stow_new_len}, hist_stows_stk_len={hist_stows_stk_len}:{}, hist_ends_stk_len={hist_ends_stk_len}:{}, ",
                    //     self.hist_stows_stk.last().map(|x|x.elements.len()).unwrap_or_default(),
                    //     self.hist_ends_stk.last().map(|x|x.elements.len()).unwrap_or_default(),
                    // );
                    // let stow_len=if *hist_stows_stk_len==0{None}else{
                    //     self.hist_stows_stk.get(hist_stows_stk_len-1).map(|x|x.elements.len())
                    // };
                    // println!("        first={first}, stow_new_len={stow_new_len}, stow_len={stow_len:?}, hist_prevs_ind={hist_prevs_ind}, hist_prevs_len={hist_prevs_len}",);
                    // println!("        first={first}, hist news_len={stow_new_len}, stows_len={stow_len:?}, prevs_ind={hist_prevs_ind}, fails_len={hist_fails_len},",);
                    // println!("        actual: hist news_len={}, stows_len={:?}, prevs_len={}, fails_len={}",
                    //     self.hist_news.len(),self.hist_stows.len(),self.hist_prevs.len(),self.hist_fails.len(),
                    // );
                    println!("        first={first}, hist news_len={stow_new_len} ({}), stows_len={stow_len:?} ({})",
                        self.stow_news.len(),
                        self.stows.len(),
                    );
                    // println!("        hist_stows_ind={hist_stows_ind}, stow_len={stow_len},",
                    //     self.stk.get(cur.)
                    // );

                }

                //
                if true {
                    println!("        expect2_new_len={expect_new_len2:?} ({}), expect_len2={expect_len2} ({})",self.expect_news2.len(),self.expects2.len(),);
                    // println!("        in_expect={in_expect}");
                    println!("        expect_news2=[{}]",
                        self.expect_news2.iter().enumerate()
                            .map(|(i,x)|format!("e{i}:t{}:{:?}",
                                x.tokens_start.inds2().start,
                                x.expect_type,
                            ))
                            .collect::<Vec<_>>().join(", "),
                    );
                     println!("        expects2=[{}]",
                        self.expects2.iter().enumerate()
                            .map(|(i,x)|format!("e{i}:t{}:{:?}",
                                x.tokens_start.inds2().start,
                                x.expect_type,
                            ))
                            .collect::<Vec<_>>().join(", "),
                    );
                }



                //
                if false {
                    //

                     println!("        was_news: len={was_new_len} ({})",self.was_news.len());

                    for (i,w) in self.was_news.iter().enumerate().rev() {
                        println!("            {i}: {:?}",w.name);
                    }

                    //
                     println!("        wases: ind={was_ind}, len= ({})",self.wases.len());

                    for (i,w) in self.wases.iter().enumerate().rev() {
                        println!("            {i}: {:?}",w.name);
                    }
                }
                // //
                // if true {
                //      println!("        wases: start_ind={was_start_ind}, ind={was_ind}, len={was_len} ({})",self.wases.len());

                //     for (i,w) in self.wases.iter().enumerate() {
                //         println!("            {i}: {:?}",w.name);
                //     }
                // }

                //
                // if false {
                //     println!("        expected_news_len={expected_news_len}, expect_len={expect_len}");
                //     println!("        expected news={:?}",
                //         self.expected_news.iter().map(|x|&x.expected_type).collect::<Vec<_>>(),
                //     );
                //      println!("        expected={:?}",
                //         self.expecteds.iter().map(|x|&x.expected_type).collect::<Vec<_>>(),
                //     );

                // }

                //
                if false {
                    //
                    let stow_news=self.stow_news.iter().enumerate().rev()
                        .map(|(i,h)|format!("{i}:gl:{}:t{}: {:?}",h.tokens_start.inds2().start,h.group_new_len2,h.non_term,))
                        .collect::<Vec<_>>().join(", ");
                    let stows=self.stows.iter().enumerate().rev()
                        .map(|(i,x)|format!("{i}:t{}:s:{}:f:{}:g2:{}",x.tokens_start_ind,
                            x.success.as_ref().map(|v|format!("{:?}",v.non_term)).unwrap_or_else(||"_".to_string()),
                            x.fail.as_ref().map(|v|format!("{:?}",v.non_term)).unwrap_or_else(||"_".to_string()),
                            x.success.as_ref().map(|v|format!("{}",v.group_len2)).unwrap_or_else(||"_".to_string()),
                        ))
                        .collect::<Vec<_>>().join(", ");

                    // let stow_groups1=self.stows.iter().map(|s|{
                    //     let x=s.success.as_ref().map(|s2|{
                    //         self.stow_groups1[s.stow_groups_start..s2.stow_groups_end].iter().enumerate()
                    //             .map(|(i,x)|format!("g{i}:p{}:{}",x.parent,
                    //                 x.name.as_ref().map(|x|format!("{x:?}")).unwrap_or_else(||"".to_string())
                    //             ))
                    //             .collect::<Vec<_>>().join(", ")
                    //         });

                    //     if let Some(x)=x {format!("[{x}]")}else{"[]".to_string()}
                    // }).collect::<Vec<_>>().join(",");
                    // let stow_groups1=self.stow_groups1.iter().enumerate()
                    //     .map(|(i,x)|format!("g{i}:p{}:{}",x.parent,
                    //         x.name.as_ref().map(|x|format!("{x:?}")).unwrap_or_else(||"".to_string())
                    //     ))
                    //     .collect::<Vec<_>>().join(", ");

                    println!("        hist_news: len={stow_new_len} ({}), [{stow_news:?}]",self.stow_news.len(),);
                    println!("        hist_stows {stow_len} ({}), [{stows:?}]",self.stows.len());
                    // println!("        hist_stow_groups1 [{stow_groups1}]");

                    // for (i,h) in self.stow_news.iter().enumerate() {
                    //     println!("            {i}:t{}: {:?}, gl={}",h.tokens_start.inds2().start,h.non_term,h.group_len)
                    // }

                    // //


                    // for (i,x) in self.stows.iter().enumerate().rev() {
                    //     println!("            {i}:t{}: s:{} : f:{} : g2:{}",x.tokens_start_ind,
                    //         x.success.as_ref().map(|v|format!("{:?}",v.non_term)).unwrap_or_else(||"_".to_string()),
                    //         x.fail.as_ref().map(|v|format!("{:?}",v.non_term)).unwrap_or_else(||"_".to_string()),
                    //         x.success.as_ref().map(|v|format!("{}",v.group_len2)).unwrap_or_else(||"_".to_string()),
                    //     );

                    // }


                    // if true {
                    //     for (i,x) in self.hist_stows.iter().enumerate().rev() {
                    //         if let Some(v)=&x.success_val {
                    //             println!("            s:{i}:{}",x.success_val.as_ref().map(|y|format!("{:?}",&y.grammar)).unwrap_or("_".to_string()));
                    //         }
                    //         if let Some(v)=&x.fail_val {
                    //             println!("            f:{i}:{}",x.fail_val.as_ref().map(|y|format!("{:?}",&y.grammar)).unwrap_or("_".to_string()));
                    //         }
                    //         // println!("            fs:{i}:{}",x.fail_vals.grammers.iter().map(|x|format!("{x:?}")).collect::<Vec<_>>().join(", "));
                    //     }

                    // } else
                    // if *stow_len!=0 {
                    //     let hist_stow=self.hist_stows.last().unwrap();

                    //     if let Some(hist_stow_val)=&hist_stow.success_val {
                    //         let hist_stow_groups=&self.hist_stows_groups[
                    //             hist_stow.stow_groups_start..hist_stow_val.stow_groups_end
                    //         ];
                    //         // let hist_stow_prev=&self.hist_stows_prevs[
                    //         //     hist_stow.stow_prevs_start..hist_stow_val.stow_prevs_end
                    //         // ];
                    //         println!("            s");
                    //         println!("            grammar={:?}",hist_stow_val.grammar);
                    //         println!("            groups={:?}",hist_stow_groups.iter().enumerate().map(|(i,g)|format!("{i}:p{}:{}",
                    //             g.parent,
                    //             g.name,
                    //         )).collect::<Vec<_>>());
                    //     }
                    //     if let Some(hist_stow_fail_val)=&hist_stow.fail_val {
                    //         println!("            f");
                    //         println!("            grammar={:?}",hist_stow_fail_val.grammar);

                    //     }
                    // }

                    // // //
                    // // println!("        hist_prevs_last {hist_prevs_ind}..{hist_prevs_len} : {}",
                    // //     self.hist_prevs.len(),
                    // // );

                    // // // for i in *hist_prevs_ind.. self.hist_prevs.len() //*hist_prevs_len
                    // // for (i,x) in self.hist_prevs[*hist_prevs_ind..].iter().enumerate()
                    // // {
                    // //     // let x=&self.hist_prevs[i];
                    // //     println!("            {i}:[{:?}]: {:?}",x.tokens_start_ind,x.grammar)
                    // // }

                    // //
                    // println!("        hist_fails {} : ({})",cur.hist_fails_len,self.hist_fails.len());

                    // if false {

                    //     for (i,x) in self.hist_fails.iter().enumerate().rev() {
                    //         println!("            {i}: {:?}",x.grammers);
                    //     }
                    // } else
                    // if cur.hist_fails_len!=0 {
                    //     let his_fails_last=&self.hist_fails[cur.hist_fails_len-1].grammers;

                    //     for (i,x) in his_fails_last.iter().enumerate() {
                    //         println!("            {i}: {x:?}",);
                    //     }

                    // }

                }

                //
                if false {
                    println!("        tokens {tokens:?}");
                }
            }

            //
            // if false {
            //     for (i,Work {grammar:g, work_success_len:s, work_fail_len:f, tokens,
            //         group_ind, group_len,..}) in self.stk.iter().enumerate()
            //     {
            //         // println!("    {i:3}: ps={:?}, success={s}, fail={f}, and_id={and_id}, group_ind={group_ind}, group_len={group_len}, {g:?},",tokens.inds());
            //         println!("    {i:3}: ps={:?}, success={s}, fail={f}, group_ind={group_ind}, group_len={group_len}, {g:?},",tokens.inds2());
            //     }
            // }
        }

        //
        // if cur.group_ind>=self.groups.len() {
        //     panic!("invalid group_ind={}, groups_len={}",cur.group_ind,self.groups.len());
        // }

        //try take from hist fails
        if self.grammar_try_from_hist_fails(&cur) {return Ok(());}

        //try take from hist begins
        if self.grammar_try_from_hist_stows(&cur) {return Ok(());}

        //
        match cur.grammar {
            GrammarNode::Expect(..) => {self.grammar_expect(cur);}
            // GrammarNode::Stow(..) => {self.grammar_stow(cur);}
            GrammarNode::Not(..) => {self.grammar_not(cur);}
            GrammarNode::Has(..) => {self.grammar_was(cur);}
            GrammarNode::Had(..) => {self.grammar_had(cur);}

            // GrammarNode::Prev(..) => {self.grammar_prev(cur);}
            GrammarNode::Group(..) => {self.grammar_group(cur);}
            GrammarNode::And(..) => {self.grammar_and(cur);}
            GrammarNode::Or(..) => {self.grammar_or(cur);}
            GrammarNode::Many(..) => {self.grammar_many(cur);}
            GrammarNode::NonTerm(..) => {self.grammar_non_term(cur)?;}
            GrammarNode::Error(_) => {return Err(self.grammar_error(cur));}
            GrammarNode::Always => {self.grammar_always(cur);}
            GrammarNode::Never => {self.grammar_never(cur);}

            // GrammarNode::String|GrammarNode::Identifier|GrammarNode::Int
            // |GrammarNode::Float|GrammarNode::Symbol(..)|GrammarNode::Keyword(..)
            // |GrammarNode::Eol
            GrammarNode::Primitive(..)=> { self.grammar_primitive(cur,); }

        }

        //
        Ok(())
    }

    //
    pub fn set_debug(&mut self,debug:bool) {
        self.debug=debug;
    }

    // pub fn set_hist_non_term_only(&mut self,hist_non_term_only:bool) {
    //     self.hist_non_term_only=hist_non_term_only;
    // }


    fn get_non_term(&mut self,n:NT) -> Result<&'g GrammarNode<'g,NT,P,GR>,GrammarWalkError<'g,NT>> {
        // if let Some(g)=self.non_term_cache.get(&n) {
        //     Ok(g.clone())
        // } else
        if let Some(g)=(self.grammar_func)(n.clone()) {
            // self.non_term_cache.insert(n, g.clone());
            Ok(g)
        } else {
            Err(GrammarWalkError::MissingNonTerm(n))
        }
    }
    pub fn step_count(&self) -> usize {
        self.step_count
    }
}