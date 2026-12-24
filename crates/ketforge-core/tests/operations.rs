use ketforge_core::{Circuit, Operation};

#[test]
fn operations_keep_target_and_controls_in_caller_order() {
    let mut circuit = Circuit::new(3).unwrap();

    circuit.ccx(2, 0, 1).unwrap();

    let [Operation::Gate(operation)] = circuit.operations() else {
        panic!("expected one gate, got {:?}", circuit.operations());
    };
    assert_eq!(operation.target(), 1);
    assert_eq!(operation.controls(), [2, 0]);
}

#[test]
fn swap_is_recorded_as_one_operation_with_targets_in_caller_order() {
    let mut circuit = Circuit::new(3).unwrap();

    circuit.swap(2, 0).unwrap();

    let [Operation::Swap(swap)] = circuit.operations() else {
        panic!("expected one swap, got {:?}", circuit.operations());
    };
    assert_eq!(swap.targets(), [2, 0]);
}
