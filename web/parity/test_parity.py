"""Checks the web app against Python by running the code it generates. Needs Node.js."""

import json
import subprocess
from pathlib import Path
from typing import Any

import numpy as np
import pytest

_EXPORT = Path(__file__).with_name("export.ts")
_CASES = json.loads(subprocess.run(["node", _EXPORT], check=True, capture_output=True).stdout)


@pytest.mark.parametrize("case", _CASES, ids=lambda case: case["name"])
def test_generated_python_gives_the_same_states_and_counts(case: dict[str, Any]) -> None:
    namespace: dict[str, Any] = {}

    exec(case["code"], namespace)

    states = np.array([state.amplitudes() for state in namespace["circuit"].run_steps()])
    web_states = np.array(case["steps"], dtype=float).view(np.complex128)
    np.testing.assert_allclose(web_states, states, rtol=0, atol=1e-12)
    web_counts = {
        f"{index:0{states.shape[1].bit_length() - 1}b}": count
        for index, count in enumerate(case["counts"])
        if count
    }
    assert web_counts == namespace["counts"]
