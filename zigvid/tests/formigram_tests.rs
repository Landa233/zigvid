use std::collections::HashMap;
use std::hash::Hash;
use zigvid::{barcodes::bar::Bar, formigram::formigram::Formigram};

#[test]
fn merging() {
    let mut formigram = Formigram::new(4);
    formigram.add_node((0, 0), vec![]);

    formigram.add_node((1, 0), vec![(0, 0)]);
    formigram.add_node((1, 1), vec![(0, 0)]);
    formigram.add_node((1, 2), vec![]);

    formigram.add_node((2, 0), vec![(1, 0)]);
    formigram.add_node((2, 1), vec![(1, 0)]);
    formigram.add_node((2, 2), vec![(1, 1)]);
    formigram.add_node((2, 3), vec![(1, 2)]);

    formigram.add_node((3, 0), vec![(2, 0), (2, 1), (2, 2), (2, 3)]);

    formigram.to_barcodes();
}

#[test]
fn merging_start() {
    let mut formigram = Formigram::new(4);
    formigram.add_node((0, 0), vec![]);
    formigram.add_node((0, 1), vec![]);
    formigram.add_node((0, 2), vec![]);
    formigram.add_node((0, 3), vec![]);

    formigram.add_node((1, 0), vec![(0, 0), (0, 1), (0, 2), (0, 3)]);

    formigram.merge_paths((1, 0));
    println!("{:?}", formigram);
}

#[test]
fn grafting() {
    let mut formigram = Formigram::new(3);

    formigram.add_node((0, 0), vec![]);
    formigram.add_node((0, 1), vec![]);

    formigram.add_node((1, 0), vec![(0, 0)]);
    formigram.add_node((1, 1), vec![(0, 1)]);
    formigram.add_node((1, 2), vec![(0, 1)]);

    formigram.add_node((2, 0), vec![(1, 0), (1, 1)]);
    formigram.add_node((2, 1), vec![(1, 2)]);

    let barcodes = formigram.merge_paths((2, 0));

    println!("{:?}", "Barcodes:");
    for bar in barcodes {
        println!("{:?}", bar);
    }

    formigram.check_if_graph();
}

#[test]
fn splitting_and_merging() {
    let mut formigram = Formigram::new(4);

    formigram.add_node((0, 0), vec![]);

    formigram.add_node((1, 0), vec![(0, 0)]);
    formigram.add_node((1, 1), vec![(0, 0)]);
    formigram.add_node((1, 2), vec![(0, 0)]);

    formigram.add_node((2, 0), vec![(1, 0)]);
    formigram.add_node((2, 1), vec![(1, 1)]);
    formigram.add_node((2, 2), vec![(1, 1)]);
    formigram.add_node((2, 3), vec![(1, 2)]);

    formigram.add_node((3, 0), vec![(2, 0), (2, 1)]);
    formigram.add_node((3, 1), vec![(2, 2)]);
    formigram.add_node((3, 2), vec![(2, 3)]);

    let barcodes = formigram.merge_paths((3, 0));

    println!("{:?}", "Barcodes:");
    for bar in barcodes.iter() {
        println!("{:?}", bar);
    }

    debug_assert!(barcodes == vec![Bar::OpenOpen(1, 2)]);

    formigram.check_if_graph();
}

#[test]
fn merging1() {
    let mut formigram = Formigram::new(3);

    formigram.add_node((0, 0), vec![]);

    formigram.add_node((1, 0), vec![(0, 0)]);
    formigram.add_node((1, 1), vec![(0, 0)]);

    formigram.add_node((2, 0), vec![(1, 0), (1, 1)]);

    let barcodes = formigram.merge_paths((2, 0));

    println!("{:?}", "Barcodes:");
    for bar in barcodes.iter() {
        println!("{:?}", bar);
    }

    debug_assert!(barcodes == vec![Bar::OpenOpen(1, 1)]);
    formigram.check_if_graph();
}

#[test]
fn merging2() {
    let mut formigram = Formigram::new(3);

    formigram.add_node((0, 0), vec![]);
    formigram.add_node((0, 1), vec![]);

    formigram.add_node((1, 0), vec![(0, 0)]);
    formigram.add_node((1, 1), vec![(0, 0)]);
    formigram.add_node((1, 2), vec![(0, 1)]);

    formigram.add_node((2, 0), vec![(1, 0), (1, 1), (1, 2)]);

    let barcodes = formigram.merge_paths((2, 0));

    println!("{:?}", "Barcodes:");
    for bar in barcodes.iter() {
        println!("{:?}", bar);
    }

    debug_assert!(barcodes == vec![Bar::OpenOpen(1, 1), Bar::ClosedOpen(0, 1)]);
    formigram.check_if_graph();
}

#[test]
fn merging3() {
    let mut formigram = Formigram::new(3);

    formigram.add_node((0, 0), vec![]);
    formigram.add_node((0, 1), vec![]);

    formigram.add_node((1, 0), vec![(0, 0)]);
    formigram.add_node((1, 1), vec![(0, 0)]);
    formigram.add_node((1, 2), vec![(0, 1)]);
    formigram.add_node((1, 3), vec![(0, 1)]);

    formigram.add_node((2, 0), vec![(1, 0), (1, 1), (1, 2), (1, 3)]);

    let barcodes = formigram.merge_paths((2, 0));

    println!("{:?}", "Barcodes:");
    for bar in barcodes.iter() {
        println!("{:?}", bar);
    }

    debug_assert!(
        barcodes
            == vec![
                Bar::OpenOpen(1, 1),
                Bar::OpenOpen(1, 1),
                Bar::ClosedOpen(0, 1)
            ]
    );
    formigram.check_if_graph();
}

#[test]
fn merging4() {
    let mut formigram = Formigram::new(3);

    formigram.add_node((0, 0), vec![]);

    formigram.add_node((1, 0), vec![]);
    formigram.add_node((1, 1), vec![(0, 0)]);

    formigram.add_node((2, 0), vec![(1, 0), (1, 1)]);

    let barcodes = formigram.merge_paths((2, 0));

    println!("{:?}", "Barcodes:");
    for bar in barcodes.iter() {
        println!("{:?}", bar);
    }

    debug_assert_eq!(barcodes, vec![Bar::ClosedOpen(1, 1)]);

    formigram.check_if_graph();
}

#[test]
fn merging5() {
    let mut formigram = Formigram::new(3);

    formigram.add_node((0, 0), vec![]);
    formigram.add_node((0, 1), vec![]);

    formigram.add_node((1, 0), vec![(0, 0)]);
    formigram.add_node((1, 1), vec![(0, 1)]);

    formigram.add_node((2, 0), vec![(1, 0), (1, 1)]);

    let barcodes = formigram.merge_paths((2, 0));

    println!("{:?}", "Barcodes:");
    for bar in barcodes.iter() {
        println!("{:?}", bar);
    }

    debug_assert!(barcodes == vec![Bar::ClosedOpen(0, 1)]);
    formigram.check_if_graph();
}

#[test]
fn merging6() {
    let mut formigram = Formigram::new(2);

    formigram.add_node((0, 0), vec![]);
    formigram.add_node((0, 1), vec![]);
    formigram.add_node((0, 2), vec![]);
    formigram.add_node((0, 3), vec![]);

    formigram.add_node((1, 0), vec![(0, 0), (0, 1), (0, 2), (0, 3)]);

    let barcodes = formigram.merge_paths((1, 0));

    println!("{:?}", "Barcodes:");
    for bar in barcodes.iter() {
        println!("{:?}", bar);
    }

    debug_assert!(
        barcodes
            == vec![
                Bar::ClosedOpen(0, 0),
                Bar::ClosedOpen(0, 0),
                Bar::ClosedOpen(0, 0)
            ]
    );
    formigram.check_if_graph();
}

#[test]
fn prune1() {
    let mut formigram = Formigram::new(3);

    formigram.add_node((0, 0), vec![]);

    formigram.add_node((1, 0), vec![(0, 0)]);

    formigram.add_node((2, 0), vec![(1, 0)]);

    let barcode = formigram.prune_branch((2, 0));

    println!("{:?}", "Barcode:");
    println!("{:?}", barcode);

    formigram.check_if_graph();
    debug_assert!(barcode == Bar::ClosedClosed(0, 2));
}

#[test]
fn prune2() {
    let mut formigram = Formigram::new(4);

    formigram.add_node((0, 0), vec![]);

    formigram.add_node((1, 0), vec![(0, 0)]);

    formigram.add_node((2, 0), vec![(1, 0)]);
    formigram.add_node((2, 1), vec![(1, 0)]);

    formigram.add_node((3, 0), vec![(2, 0)]);
    formigram.add_node((3, 1), vec![(2, 1)]);

    let barcode = formigram.prune_branch((3, 1));

    println!("{:?}", "Barcode:");
    println!("{:?}", barcode);

    formigram.check_if_graph();
    println!("{:?}", formigram);

    debug_assert!(barcode == Bar::OpenClosed(2, 3));
}

#[test]
fn prune3() {
    let mut formigram = Formigram::new(4);

    formigram.add_node((0, 0), vec![]);

    let barcode = formigram.prune_branch((0, 0));

    println!("{:?}", "Barcode:");
    println!("{:?}", barcode);

    formigram.check_if_graph();
    println!("{:?}", formigram);

    debug_assert!(barcode == Bar::ClosedClosed(0, 0));
}

#[test]
fn integration1() {
    let mut formigram = Formigram::new(3);

    formigram.add_node((0, 0), vec![]);
    formigram.add_node((0, 1), vec![]);

    formigram.add_node((1, 0), vec![(0, 0)]);
    formigram.add_node((1, 1), vec![(0, 0)]);
    formigram.add_node((1, 2), vec![(0, 0)]);
    formigram.add_node((1, 3), vec![(0, 1)]);

    formigram.add_node((2, 0), vec![(1, 0), (1, 1)]);
    formigram.add_node((2, 1), vec![(1, 2), (1, 3)]);

    let barcodes = formigram.to_barcodes();
    println!("{:?}", "Barcodes:");
    for bar in barcodes.iter() {
        println!("{:?}", bar);
    }
    let target_barcode = vec![
        Bar::OpenOpen(1, 1),
        Bar::ClosedOpen(0, 1),
        Bar::OpenClosed(1, 2),
        Bar::ClosedClosed(0, 2),
    ];
    debug_assert!(
        are_multisets_equal(&barcodes, &target_barcode),
        "Barcodes do not match the expected output"
    );

    formigram.check_if_graph();
}

#[test]
fn integration2() {
    let mut formigram = Formigram::new(4);

    formigram.add_node((0, 0), vec![]);

    formigram.add_node((1, 0), vec![(0, 0)]);
    formigram.add_node((1, 1), vec![(0, 0)]);
    formigram.add_node((1, 2), vec![(0, 0)]);

    formigram.add_node((2, 0), vec![(1, 0), (1, 1)]);
    formigram.add_node((2, 1), vec![(1, 2)]);

    formigram.add_node((3, 0), vec![(2, 0), (2, 1)]);

    let barcodes = formigram.to_barcodes();
    println!("{:?}", "Barcodes:");
    for bar in barcodes.iter() {
        println!("{:?}", bar);
    }

    let target_barcode = vec![
        Bar::OpenOpen(1, 1),
        Bar::OpenOpen(1, 2),
        Bar::ClosedClosed(0, 3),
    ];

    debug_assert!(
        are_multisets_equal(&barcodes, &target_barcode),
        "Barcodes do not match the expected output"
    );

    formigram.check_if_graph();
}

#[test]
fn integration3() {
    let mut formigram = Formigram::new(11);

    formigram.add_node((0, 0), vec![]);

    formigram.add_node((1, 0), vec![(0, 0)]);
    formigram.add_node((1, 1), vec![]);
    formigram.add_node((1, 2), vec![]);

    formigram.add_node((2, 0), vec![(1, 0)]);
    formigram.add_node((2, 1), vec![(1, 1), (1, 2)]);

    formigram.add_node((3, 0), vec![(2, 0), (2, 1)]);

    println!("{:?}", formigram);
    formigram.add_node((4, 0), vec![(3, 0)]);

    formigram.add_node((5, 0), vec![(4, 0)]);
    formigram.add_node((5, 1), vec![(4, 0)]);

    formigram.add_node((6, 0), vec![(5, 0)]);
    formigram.add_node((6, 1), vec![(5, 0)]);
    formigram.add_node((6, 2), vec![(5, 1)]);

    formigram.add_node((7, 0), vec![(6, 0)]);
    formigram.add_node((7, 1), vec![(6, 1)]);
    formigram.add_node((7, 2), vec![(6, 2)]);
    formigram.add_node((7, 3), vec![(6, 2)]);

    formigram.add_node((8, 0), vec![(7, 0)]);
    formigram.add_node((8, 1), vec![(7, 1)]);
    formigram.add_node((8, 2), vec![(7, 2)]);
    formigram.add_node((8, 3), vec![(7, 3)]);

    formigram.add_node((9, 0), vec![(8, 0), (8, 1), (8, 2)]);
    formigram.add_node((9, 1), vec![(8, 3)]);

    formigram.add_node((10, 0), vec![(9, 0)]);

    let barcodes = formigram.to_barcodes();
    println!("{:?}", "Barcodes:");
    for bar in barcodes.iter() {
        println!("{:?}", bar);
    }

    println!("{:?}", formigram);

    formigram.check_if_graph();
}

#[allow(dead_code)]
fn are_multisets_equal<T: Eq + Hash + Clone>(a: &[T], b: &[T]) -> bool {
    let count = |vec: &[T]| -> HashMap<T, usize> {
        let mut map = HashMap::new();
        for item in vec {
            *map.entry(item.clone()).or_insert(0) += 1;
        }
        map
    };

    count(a) == count(b)
}
