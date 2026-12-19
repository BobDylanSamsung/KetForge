import ketforge


def test_core_version_is_non_empty() -> None:
    assert ketforge.core_version()
