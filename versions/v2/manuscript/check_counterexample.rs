use std::{collections::HashMap,env};
type Pair=(usize,usize);
const S:[usize;4]=[4,22,35,38];
const MODES:[(bool,bool);4]=[(false,false),(false,true),(true,false),(true,true)];
const NAMES:[&str;4]=["FvF","FvA","AvF","AvA"];
fn index(mode:(bool,bool))->usize{2*usize::from(mode.0)+usize::from(mode.1)}
// Mover-relative tabulation: after a move, the roles and conventions swap.
fn tabulate(s:&[usize],bound:usize)->Vec<[Pair;4]>{
    let mut rows=vec![[(0,0);4];bound+1];
    for h in 0..=bound {for (i,&(antagonistic,other)) in MODES.iter().enumerate(){
        let candidates=s.iter().copied().filter(|&step|step>0&&step<=h).map(|step|{
            let v=rows[h-step][index((other,antagonistic))];(step+v.1,v.0)
        });
        rows[h][i]=candidates.max_by_key(|&(own,opp)|
            (own,if antagonistic{-(opp as isize)}else{opp as isize})).unwrap_or((0,0));
    }}rows
}
// A second implementation keeps Alice/Bob coordinates fixed and recurses on turns.
fn global(s:&[usize],h:usize,turn:usize,ant:[bool;2],memo:&mut HashMap<(usize,usize),[usize;2]>)->[usize;2]{
    if let Some(&v)=memo.get(&(h,turn)){return v}
    let mut optimum:Option<[usize;2]>=None;
    for &step in s {if step==0||step>h{continue}
        let mut candidate=global(s,h-step,1-turn,ant,memo);candidate[turn]+=step;
        let better=match optimum{None=>true,Some(best)=>{
            candidate[turn]>best[turn] || (candidate[turn]==best[turn] &&
            if ant[turn]{candidate[1-turn]<best[1-turn]}else{candidate[1-turn]>best[1-turn]})
        }};
        if better{optimum=Some(candidate)}
    }
    let value=optimum.unwrap_or([0,0]);memo.insert((h,turn),value);value
}
fn independently_check(s:&[usize],bound:usize)->Vec<[Pair;4]>{
    let rows=tabulate(s,bound);
    for (i,&(a,b)) in MODES.iter().enumerate(){
        let mut memo=HashMap::new();
        for h in 0..=bound{let v=global(s,h,0,[a,b],&mut memo);assert_eq!(rows[h][i],(v[0],v[1]),"h={h}, mode={}",NAMES[i]);}
    }rows
}
fn main(){
    let rows=independently_check(&S,199);
    assert_eq!(rows[161],[(84,77),(83,78),(84,77),(83,78)]);
    assert_eq!(rows[199],[(115,84),(115,84),(116,83),(116,83)]);
    let control=independently_check(&[3,5],14);
    assert_eq!(control[14][0],(8,6));assert_eq!(control[14][3],(8,5));
    let published=independently_check(&[4,5,9],70);
    assert_eq!(published[61][0],(33,28));assert_eq!(published[61][1],(32,29));
    assert_eq!(published[70][0],(37,33));assert_eq!(published[70][2],(38,32));
    let five=independently_check(&[3,5,12,16,30],83);
    assert_eq!(five[83][0],(48,35));assert_eq!(five[83][3],(47,36));
    let mut dilation_checks=0usize;
    for k in 1..=4 {
        let scaled:Vec<_>=S.iter().map(|s|k*s).collect();
        let computed=tabulate(&scaled,200*k-1);
        for h in 0..=199 {for r in 0..k {for mode in 0..4 {
            assert_eq!(computed[k*h+r][mode],(k*rows[h][mode].0,k*rows[h][mode].1));
            dilation_checks+=1;
        }}}
    }
    if env::args().any(|x|x=="--csv"){
        println!("heap,FvF_first,FvF_second,FvA_first,FvA_second,AvF_first,AvF_second,AvA_first,AvA_second");
        for(h,row)in rows.iter().enumerate(){print!("{h}");for &(a,b) in row{print!(",{a},{b}")}println!();}
    }else{
        println!("S = {{4,22,35,38}}");
        for h in [161,199] {print!("heap {h}:");for(i,&v)in rows[h].iter().enumerate(){print!(" {}=({},{})",NAMES[i],v.0,v.1);}println!();}
        println!("Two exact implementations agree for all 800 heap/convention pairs, heaps 0 through 199.");
        println!("Source controls: S={{3,5}}, h=14; S={{4,5,9}}, h=61,70; and the five-action witness S={{3,5,12,16,30}}, h=83: all matched.");
        println!("Dilation controls: {dilation_checks} exact profile comparisons for k=1..4, h=0..199, r=0..k-1.");
        for h in [161,199] {println!("Final-move candidates at heap {h}, columns FvF FvA AvF AvA:");
            for step in S{print!("s={step}:");for &(a,b) in &MODES {let v=rows[h-step][index((b,a))];print!(" ({},{})",step+v.1,v.0);}println!();}
        }
    }
}
