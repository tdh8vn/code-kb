# python_function_basic.py
# Tests: Basic function definitions, parameters, return types
#
# EXPECTED RESULTS:
# Definitions:
#   - Function: greet (line 21)
#   - Function: calculate_sum (line 28)
#   - Function: process_items (line 38)
#   - Function: with_default_args (line 50)
#
# Parameters:
#   - greet: name (str)
#   - calculate_sum: a (int), b (int) -> int
#   - process_items: items (List[str]) -> List[str]
#   - with_default_args: value (int), multiplier (int) = 2
#
# Calls:
#   - greet → print
#   - process_items → item.upper
#   - process_items → result.append

"""
Basic function samples for testing parser functionality.
Tests function definitions, parameters, return types, and docstrings.
"""

from typing import List, Optional


def greet(name: str) -> str:
    """
    Greet a person by name.
    
    Args:
        name: The name of the person to greet
        
    Returns:
        A greeting message
    """
    message = f"Hello, {name}!"
    print(message)
    return message


def calculate_sum(a: int, b: int) -> int:
    """Calculate the sum of two integers."""
    result = a + b
    return result


def process_items(items: List[str]) -> List[str]:
    """
    Process a list of items by converting to uppercase.
    
    Args:
        items: List of strings to process
        
    Returns:
        List of uppercase strings
    """
    result = []
    for item in items:
        processed = item.upper()  # Call: str.upper
        result.append(processed)  # Call: list.append
    return result


def with_default_args(value: int, multiplier: int = 2, suffix: str = "") -> str:
    """Function with default arguments."""
    result = value * multiplier
    return f"{result}{suffix}"


def variadic_function(*args, **kwargs) -> dict:
    """Function with variadic arguments."""
    return {
        "args": args,
        "kwargs": kwargs,
        "count": len(args) + len(kwargs)
    }


def nested_function_example(outer_value: int) -> callable:
    """Function containing nested function definition."""
    
    def inner_function(inner_value: int) -> int:
        """Nested function that uses outer scope."""
        return outer_value + inner_value
    
    return inner_function
