import pytest

from ketforge import Circuit


def test_sample_keys_put_qubit_zero_rightmost() -> None:
    state = Circuit(3).x(0).run()

    assert state.sample(10) == {"001": 10}


def test_sample_with_seed_reproduces_pinned_counts() -> None:
    state = Circuit(2).h(0).h(1).run()

    counts = state.sample(100, seed=7)

    assert list(counts.items()) == [("00", 25), ("01", 30), ("10", 23), ("11", 22)]


def test_sample_without_seed_returns_all_shots() -> None:
    state = Circuit(1).h(0).run()

    counts = state.sample(1000)

    assert sum(counts.values()) == 1000


@pytest.mark.parametrize("shots", [0, -1])
def test_sample_rejects_non_positive_shots(shots: int) -> None:
    state = Circuit(1).run()

    with pytest.raises(ValueError, match="shots"):
        state.sample(shots)
