# python_lambdas.py
# Tests: Python lambda expressions and nested function callbacks (REQ-16)
#
# EXPECTED RESULTS - Callback Body Calls:
#
# sort_by_priority function:
#   Line 24: sorted() - top-level call
#   Line 24 (lambda): x.get_priority() - CALLBACK BODY CALL
#
# filter_and_map function:
#   Line 33: filter() - top-level call
#   Line 33 (lambda): x.is_valid() - CALLBACK BODY CALL
#   Line 34: list() - top-level call
#   Line 34: map() - nested call
#   Line 34 (lambda): x.get_name() - CALLBACK BODY CALL
#
# nested_lambdas function:
#   Line 46: map() - top-level call
#   Line 46 (outer lambda): map() - CALLBACK BODY CALL
#   Line 46 (inner lambda): process_value() - NESTED CALLBACK BODY CALL
#
# reduce_with_lambda function:
#   Line 58: reduce() - top-level call
#   Line 58 (lambda): calculate_sum() - CALLBACK BODY CALL
#
# Total Callback Body Calls: 7+
# Nesting Levels: Up to 2 (lambda -> lambda)

"""
Test Python lambda expressions with callback body call tracking.
Critical for REQ-16: Callback Body Call Tracking
"""

from functools import reduce
from typing import List, Any


def sort_by_priority(items: List[Any]) -> List[Any]:
    """Sort items by priority using lambda."""
    return sorted(items, key=lambda x: x.get_priority())  # Call: x.get_priority


def filter_and_map(items: List[Any]) -> List[str]:
    """Filter and map with lambda expressions."""
    # Filter with lambda
    valid_items = filter(lambda x: x.is_valid(), items)  # Call: x.is_valid
    # Map with lambda
    names = list(map(lambda x: x.get_name(), valid_items))  # Calls: list, map, x.get_name
    return names


def filter_with_condition(data: List[int]) -> List[int]:
    """Filter with lambda and method call."""
    result = list(filter(lambda x: validate_number(x), data))  # Calls: list, filter, validate_number
    return result


def nested_lambdas(matrix: List[List[int]]) -> List[List[int]]:
    """Nested lambda expressions."""
    # Outer map with inner map
    result = list(map(lambda row: list(map(lambda val: process_value(val), row)), matrix))
    # Calls: outer list, outer map, inner list, inner map, process_value
    return result


def multiple_operations(items: List[Any]) -> Any:
    """Chain of operations with lambdas."""
    filtered = filter(lambda x: x.is_active(), items)  # Call: x.is_active
    sorted_items = sorted(filtered, key=lambda x: x.get_score())  # Calls: sorted, x.get_score
    mapped = map(lambda x: transform(x), sorted_items)  # Calls: map, transform
    return list(mapped)  # Call: list


def reduce_with_lambda(numbers: List[int]) -> int:
    """Reduce with lambda callback."""
    total = reduce(lambda acc, x: calculate_sum(acc, x), numbers, 0)  # Calls: reduce, calculate_sum
    return total


def key_extraction(items: List[dict]) -> List[Any]:
    """Extract keys using lambda."""
    keys = map(lambda item: item.get('key'), items)  # Calls: map, item.get
    return list(keys)  # Call: list


def lambda_with_multiple_calls(items: List[Any]) -> List[Any]:
    """Lambda with multiple function calls in body."""
    result = map(lambda x: process_item(validate_item(x)), items)  # Calls: map, process_item, validate_item
    return list(result)


def conditional_lambda(items: List[Any]) -> List[Any]:
    """Lambda with conditional expression and calls."""
    result = map(
        lambda x: get_default() if x.is_null() else x.get_value(),  # Calls: get_default, x.is_null, x.get_value
        items
    )
    return list(result)


def lambda_in_comprehension(items: List[Any]) -> List[Any]:
    """Lambda used in comprehension."""
    # List comprehension with lambda
    processed = [apply_lambda(lambda x: x.transform(), item) for item in items]
    # Calls: apply_lambda, x.transform (inside lambda)
    return processed


def nested_function_with_calls():
    """Nested function definition with calls (not lambda but similar concept)."""

    def inner_function(x):
        # Calls inside nested function
        validated = validate_input(x)  # Call: validate_input
        processed = process_data(validated)  # Call: process_data
        return format_output(processed)  # Call: format_output

    items = get_items()  # Call: get_items
    results = map(inner_function, items)  # Call: map
    return list(results)


def decorator_with_lambda(func):
    """Decorator using lambda."""
    return lambda *args, **kwargs: log_call(func(*args, **kwargs))  # Calls: log_call, func


def max_with_key(items: List[Any]) -> Any:
    """Max with lambda key function."""
    return max(items, key=lambda x: x.calculate_priority())  # Calls: max, x.calculate_priority


def min_with_key(items: List[Any]) -> Any:
    """Min with lambda key function."""
    return min(items, key=lambda x: x.get_weight())  # Calls: min, x.get_weight


def sorted_with_lambda(items: List[Any]) -> List[Any]:
    """Sorted with lambda key and reverse."""
    return sorted(
        items,
        key=lambda x: (x.get_category(), x.get_priority()),  # Calls: x.get_category, x.get_priority
        reverse=True
    )


def any_all_with_lambda(items: List[Any]) -> tuple:
    """Use any() and all() with lambda predicates."""
    has_valid = any(lambda x: x.is_valid(), items)  # Calls: any, x.is_valid
    all_active = all(lambda x: x.is_active(), items)  # Calls: all, x.is_active
    return (has_valid, all_active)


def groupby_with_lambda(items: List[Any]) -> dict:
    """Group items using lambda key."""
    from itertools import groupby

    sorted_items = sorted(items, key=lambda x: x.get_category())  # Calls: sorted, x.get_category
    grouped = groupby(sorted_items, key=lambda x: x.get_category())  # Calls: groupby, x.get_category

    result = {}
    for key, group in grouped:
        result[key] = list(group)

    return result


# Helper functions (stubs)
def validate_number(x: int) -> bool:
    return x > 0


def process_value(val: int) -> int:
    return val * 2


def transform(x: Any) -> Any:
    return x


def calculate_sum(acc: int, x: int) -> int:
    return acc + x


def process_item(x: Any) -> Any:
    return x


def validate_item(x: Any) -> Any:
    return x


def get_default() -> Any:
    return None


def apply_lambda(func, item):
    return func(item)


def validate_input(x: Any) -> Any:
    return x


def process_data(x: Any) -> Any:
    return x


def format_output(x: Any) -> str:
    return str(x)


def get_items() -> List[Any]:
    return []


def log_call(result: Any) -> Any:
    print(f"Called with result: {result}")
    return result


# Module exports (for testing)
__all__ = [
    'sort_by_priority',
    'filter_and_map',
    'filter_with_condition',
    'nested_lambdas',
    'multiple_operations',
    'reduce_with_lambda',
    'key_extraction',
    'lambda_with_multiple_calls',
    'conditional_lambda',
    'nested_function_with_calls',
    'max_with_key',
    'min_with_key',
    'sorted_with_lambda',
    'groupby_with_lambda',
]
