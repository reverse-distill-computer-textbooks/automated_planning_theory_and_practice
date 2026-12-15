use std::collections::{HashSet, VecDeque};
const ACTIONS: [(u8,u8);4] = [(0,1),(1,2),(1,4),(6,8)];

fn search(start:u8, goal:u8, backward:bool)->Option<usize>{
    let initial=if backward{goal}else{start};
    let mut todo=VecDeque::from([(initial,0)]);
    let mut seen=HashSet::from([initial]);
    while let Some((mask,depth))=todo.pop_front(){
        let (target,need)=if backward{(start,mask)}else{(mask,goal)};
        if target & need == need {return Some(depth);}
        for (pre,add) in ACTIONS {
            let nxt=if backward {
                if mask & add == 0 {continue;}
                (mask & !add)|pre
            } else {
                if mask & pre != pre {continue;}
                mask|add
            };
            if seen.insert(nxt){todo.push_back((nxt,depth+1));}
        }
    }
    None
}

fn feasible(edges:&[(usize,usize,i32)])->bool{
    let mut d=[0;3];
    for _ in 0..3 {
        let mut changed=false;
        for &(u,v,bound) in edges {
            if d[v]>d[u]+bound {d[v]=d[u]+bound;changed=true;}
        }
        if !changed{return true;}
    }
    false
}

fn constraints(p:i32,q:i32,deadline:i32)->[(usize,usize,i32);5]{
    [(0,1,p),(1,0,-p),(1,2,q),(2,1,-q),(0,2,deadline)]
}

fn brute(start:u8,goal:u8)->Option<usize>{
    for length in 0..5{
        for mut code in 0..4_usize.pow(length as u32){
            let mut mask=start;
            let mut valid=true;
            for _ in 0..length {
                let (pre,add)=ACTIONS[code%4];
                code/=4;
                if mask & pre != pre {valid=false;break;}
                mask|=add;
            }
            if valid && mask & goal == goal {return Some(length);}
        }
    }
    None
}

fn checks(){
    for start in 0..16 {
        for goal in 0..16{
            let reference=brute(start,goal);
            assert_eq!(search(start,goal,false),reference);
            assert_eq!(search(start,goal,true),reference);
        }
    }
    for p in 0..5 {
        for q in 0..5 {
            for deadline in 0..10{
                let oracle=(0..9).any(|x|(0..9).any(|y|x==p && y-x==q && y<=deadline));
                assert_eq!(feasible(&constraints(p,q,deadline)),oracle);
            }
        }
    }
}
#[test]
fn all_fixtures(){checks();}

fn main(){
    if std::env::args().any(|a|a=="--test") {
        checks();
        println!("256 planning comparisons; 250 temporal comparisons");
    } else {
        println!("Paper-kit steps: forward={}, backward={}", search(0,8,false).unwrap(),search(0,8,true).unwrap());
        assert!(feasible(&constraints(2,3,5)) && !feasible(&constraints(2,3,4)));
        println!("Craft schedule: deadline 5 feasible; deadline 4 infeasible");
    }
}
