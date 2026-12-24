from importlib.metadata import version

import ketforge


def test_version_matches_the_installed_package() -> None:
    assert ketforge.__version__ == version("ketforge")
