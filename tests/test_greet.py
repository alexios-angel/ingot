import pytest
from ingot import greet


def test_greets_from_rust():
    assert greet("Ada") == "Hello, Ada!"


def test_refuses_what_is_no_text():
    with pytest.raises(TypeError):
        greet(3)  # ty: ignore[invalid-argument-type]
