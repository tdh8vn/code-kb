# python_decorator.py
# Tests: Decorated functions, decorator definitions, decorator chains
#
# EXPECTED RESULTS:
# Definitions:
#   - Function: timer (decorator)
#   - Function: retry (parameterized decorator)
#   - Function: validate_args (decorator)
#   - Function: singleton (class decorator)
#   - Function: slow_function (decorated)
#   - Function: flaky_operation (decorated)
#   - Function: process_data (multi-decorated)
#   - Class: DatabaseConnection (decorated class)
#
# Decorator Applications:
#   - slow_function: @timer
#   - flaky_operation: @retry(max_attempts=3)
#   - process_data: @timer, @validate_args
#   - DatabaseConnection: @singleton
#
# Calls inside decorators:
#   - timer → time.time, print, func()
#   - retry → func(), time.sleep

"""
Decorator patterns for testing decorator resolution.
Tests decorator functions, parameterized decorators, and decorator chains.
"""

import time
import functools
from typing import Callable, Any, TypeVar, ParamSpec

P = ParamSpec('P')
T = TypeVar('T')


def timer(func: Callable[P, T]) -> Callable[P, T]:
    """
    Decorator that times function execution.
    
    Calls made:
    - time.time() x2
    - print()
    - func(*args, **kwargs)
    """
    @functools.wraps(func)
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> T:
        start = time.time()  # Call: time.time
        try:
            result = func(*args, **kwargs)  # Call: decorated function
            return result
        finally:
            end = time.time()  # Call: time.time
            duration = end - start
            print(f"{func.__name__} took {duration:.4f}s")  # Call: print
    return wrapper


def retry(max_attempts: int = 3, delay: float = 1.0):
    """
    Parameterized decorator for retry logic.
    
    Usage: @retry(max_attempts=5, delay=0.5)
    
    Calls made inside:
    - func(*args, **kwargs)
    - time.sleep(delay)
    - print() for logging
    """
    def decorator(func: Callable[P, T]) -> Callable[P, T]:
        @functools.wraps(func)
        def wrapper(*args: P.args, **kwargs: P.kwargs) -> T:
            last_exception = None
            for attempt in range(max_attempts):
                try:
                    return func(*args, **kwargs)  # Call: decorated function
                except Exception as e:
                    last_exception = e
                    print(f"Attempt {attempt + 1} failed: {e}")  # Call: print
                    if attempt < max_attempts - 1:
                        time.sleep(delay)  # Call: time.sleep
            raise last_exception
        return wrapper
    return decorator


def validate_args(func: Callable[P, T]) -> Callable[P, T]:
    """
    Decorator that validates function arguments are not None.
    
    Calls made:
    - func(*args, **kwargs)
    - ValueError() constructor
    """
    @functools.wraps(func)
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> T:
        for i, arg in enumerate(args):
            if arg is None:
                raise ValueError(f"Argument {i} cannot be None")
        for key, value in kwargs.items():
            if value is None:
                raise ValueError(f"Keyword argument '{key}' cannot be None")
        return func(*args, **kwargs)  # Call: decorated function
    return wrapper


def singleton(cls):
    """
    Class decorator that ensures only one instance exists.
    
    Calls made:
    - cls(*args, **kwargs) - constructor
    """
    instances = {}
    
    @functools.wraps(cls)
    def get_instance(*args, **kwargs):
        if cls not in instances:
            instances[cls] = cls(*args, **kwargs)  # Call: class constructor
        return instances[cls]
    
    return get_instance


# Decorated functions

@timer
def slow_function(n: int) -> int:
    """A slow function decorated with @timer."""
    time.sleep(0.1)  # Call: time.sleep
    return sum(range(n))  # Call: sum, range


@retry(max_attempts=3, delay=0.5)
def flaky_operation() -> str:
    """A function that may fail, decorated with @retry."""
    import random
    if random.random() < 0.7:  # Call: random.random
        raise ConnectionError("Random failure")
    return "Success!"


@timer
@validate_args
def process_data(data: list, multiplier: int) -> list:
    """
    Multi-decorated function.
    
    Decorators applied (outer to inner):
    1. @timer - times execution
    2. @validate_args - validates arguments
    """
    result = []
    for item in data:
        result.append(item * multiplier)  # Call: list.append
    return result


@singleton
class DatabaseConnection:
    """
    Singleton database connection class.
    
    Decorated with @singleton to ensure only one instance.
    """
    
    def __init__(self, host: str = "localhost", port: int = 5432):
        """Initialize database connection."""
        self.host = host
        self.port = port
        self.connected = False
        print(f"Creating connection to {host}:{port}")  # Call: print
    
    def connect(self) -> None:
        """Connect to database."""
        if not self.connected:
            print("Connecting...")  # Call: print
            self.connected = True
    
    def disconnect(self) -> None:
        """Disconnect from database."""
        if self.connected:
            print("Disconnecting...")  # Call: print
            self.connected = False


def create_logging_decorator(log_prefix: str):
    """
    Factory function that creates a decorator with custom prefix.
    
    This is a decorator factory pattern.
    """
    def decorator(func: Callable[P, T]) -> Callable[P, T]:
        @functools.wraps(func)
        def wrapper(*args: P.args, **kwargs: P.kwargs) -> T:
            print(f"{log_prefix}: Calling {func.__name__}")  # Call: print
            result = func(*args, **kwargs)
            print(f"{log_prefix}: {func.__name__} returned {result}")  # Call: print
            return result
        return wrapper
    return decorator
