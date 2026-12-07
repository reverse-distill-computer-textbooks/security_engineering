//! Finite authorization model for fictional municipal archive records.
fn allowed(role:&str, class:&str, action:&str, same:bool, active:bool)->bool {
    if !active || !matches!(role,"visitor"|"curator"|"officer") ||
       !matches!(class,"public"|"team"|"sealed") {
        return false;
    }
    match action {
        "read" => class=="public" || same && (role=="officer" || (role=="curator" && class=="team")),
        "edit" => same && role=="curator" && class!="sealed",
        "review" => same && role=="officer",
        _ => false,
    }
}

const ACTIVE_SAME:[[&str;3];4]=[
    ["r","-","-"],["re","re","-"],["rv","rv","rv"],["-","-","-"],
];

fn main() {
    let mut count=0;
    for (i,role) in ["visitor","curator","officer","unknown"].into_iter().enumerate() {
        for (j,class) in ["public","team","sealed","unknown"].into_iter().enumerate() {
            for (label,action) in [('r',"read"),('e',"edit"),('v',"review"),('?',"unknown")] {
                for same in [false,true] {
                    for active in [false,true] {
                        let permitted=match (active,same,i,j) {
                            (true,true,_,0..=2)=>ACTIVE_SAME[i][j],
                            (true,false,0..=2,0)=>"r",
                            _=>"-",
                        };
                        let got=allowed(role,class,action,same,active);
                        assert_eq!(got,permitted.contains(label));
                        if got && class=="sealed" {
                            assert!(role=="officer" && same && action!="edit");
                        }
                        count+=1;
                    }
                }
            }
        }
    }
    assert_eq!(count,256);
    println!("Verified 256 archive authorization decisions.");
}
