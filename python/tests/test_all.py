import pytest
import torchling


def test_sum_as_string():
    assert torchling.sum_as_string(1, 1) == "2"
