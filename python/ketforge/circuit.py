"""The public `Circuit`."""

from ketforge import _ketforge
from ketforge.draw import render


class Circuit(_ketforge.Circuit):
    """A quantum circuit; `str(circuit)` is a text diagram.

    A subclass because a compiled class cannot gain Python methods after it is
    defined, and the native module must not import the Python package.
    """

    def __str__(self) -> str:
        return render(self)
