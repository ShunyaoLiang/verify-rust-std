//@ pred trueI() = true;

fn test() -> i32
//@ req thread_token(?_t);
/*@ ens thread_token(_t) &*&
        result == 1;
@*/
//@ on_unwind_ens false;
{
    let mut x = Vec::new();
    //@ close trueI();
    //@ close i32_own(_t, 1);
    //@ close drop_perm(true, trueI, _t, 1);
    x.push(1);
    x[0]
}
