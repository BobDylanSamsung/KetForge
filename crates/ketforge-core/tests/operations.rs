use ketforge_core::{Circuit, GateKind};

#[test]
fn operations_keep_target_and_controls_in_caller_order() {
    let mut circuit = Circuit::new(3).unwrap();

    circuit.ccx(2, 0, 1).unwrap();

    let operation = &circuit.operations()[0];
    assert_eq!(operation.target(), 1);
    assert_eq!(operation.controls(), [2, 0]);
}

#[test]
fn swap_is_recorded_as_three_cnots() {
    let mut circuit = Circuit::new(2).unwrap();

    circuit.swap(0, 1).unwrap();

    let operations = circuit.operations();
    let targets: Vec<usize> = operations.iter().map(|op| op.target()).collect();
    assert_eq!(targets, [1, 0, 1]);
    assert!(operations.iter().all(|op| op.gate().kind() == &GateKind::X));
}
