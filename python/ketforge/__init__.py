"""KetForge: an educational quantum-circuit simulator."""

from ketforge._ketforge import Operation, StateVector
from ketforge._ketforge import core_version as _core_version
from ketforge.circuit import Circuit
from ketforge.explain import explain

__version__ = _core_version()

__all__ = ["Circuit", "Operation", "StateVector", "__version__", "explain"]
