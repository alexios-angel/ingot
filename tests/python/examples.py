#!/usr/bin/env -S uv run --locked
"""What the Python package offers, and whether the examples in its documentation work.

From Ferrule, tests/python/examples.py, commit a96bf15 (https://github.com/alexios-angel/ferrule).
"""

import doctest
import inspect
import json
from collections.abc import Iterator

import ingot

PARSER = doctest.DocTestParser()


def is_function(item: object) -> bool:
    """Whether one can call it, and it isn't a class."""
    return isinstance(item, staticmethod | classmethod) or inspect.isroutine(item)


def public_items() -> Iterator[tuple[str, object]]:
    """Every class, function, method and property that is meant for others, by its name."""
    for name in ingot.__all__:
        item = getattr(ingot, name)
        if is_function(item):
            yield name, item
        # The rest are names for types, which can't have documentation.
        elif inspect.isclass(item):
            yield name, item
            yield from ((f"{name}.{member}", value) for member, value in members(item))


def members(item: type) -> Iterator[tuple[str, object]]:
    """The public methods and properties of a class."""
    for name, value in vars(item).items():
        if not name.startswith("_") and (is_function(value) or inspect.isdatadescriptor(value)):
            # What the class has for a static method in Rust has other documentation.
            yield name, getattr(item, name)


def example(name: str, item: object) -> doctest.DocTest | None:
    """The example in the documentation of an item."""
    names = {each: getattr(ingot, each) for each in ingot.__all__}
    found = PARSER.get_doctest(item.__doc__ or "", names, name, None, None)
    return found if found.examples else None


def works(test: doctest.DocTest | None) -> bool:
    """Whether there is an example that prints what it says."""
    return test is not None and doctest.DocTestRunner().run(test).failed == 0


if __name__ == "__main__":
    items = dict(public_items())
    good = {
        name for name, item in items.items() if is_function(item) and works(example(name, item))
    }
    answer = {
        "items": len(items),
        "undocumented": [name for name, item in items.items() if not item.__doc__],
        "with example": sorted(good),
        "without example": [n for n, item in items.items() if is_function(item) and n not in good],
    }
    print(json.dumps(answer))
