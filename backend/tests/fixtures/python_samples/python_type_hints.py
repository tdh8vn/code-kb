# python_type_hints.py
# Tests: Type hints, generics, TypeVar, Protocol
#
# EXPECTED RESULTS:
# Type Annotations:
#   - Variables with type hints
#   - Function parameters with types
#   - Function return types
#   - Generic types (List[T], Dict[K, V])
#   - Optional types
#   - Union types
#   - Protocol definitions
#   - TypeVar declarations
#
# Definitions:
#   - TypeVar: T, K, V, ItemType
#   - Protocol: Comparable, Serializable
#   - Generic Class: Stack[T]
#   - Generic Function: first, merge_dicts

"""
Type hints and generics for testing type annotation parsing.
Tests TypeVar, Generic, Protocol, and complex type expressions.
"""

from typing import (
    TypeVar, Generic, Protocol, 
    List, Dict, Set, Tuple, Optional, Union,
    Callable, Any, Iterator, Iterable,
    overload, runtime_checkable
)
from dataclasses import dataclass


# Type variables
T = TypeVar('T')
K = TypeVar('K')
V = TypeVar('V')
ItemType = TypeVar('ItemType', bound='Comparable')
NumberType = TypeVar('NumberType', int, float)


# Protocol definitions
@runtime_checkable
class Comparable(Protocol):
    """Protocol for comparable objects."""
    
    def __lt__(self, other: Any) -> bool:
        """Less than comparison."""
        ...
    
    def __eq__(self, other: Any) -> bool:
        """Equality comparison."""
        ...


class Serializable(Protocol):
    """Protocol for serializable objects."""
    
    def to_dict(self) -> Dict[str, Any]:
        """Convert to dictionary."""
        ...
    
    @classmethod
    def from_dict(cls, data: Dict[str, Any]) -> 'Serializable':
        """Create from dictionary."""
        ...


# Generic class
class Stack(Generic[T]):
    """
    Generic stack implementation.
    
    Type parameter T represents the type of items in the stack.
    """
    
    def __init__(self) -> None:
        """Initialize empty stack."""
        self._items: List[T] = []
    
    def push(self, item: T) -> None:
        """Push item onto stack."""
        self._items.append(item)
    
    def pop(self) -> T:
        """Pop item from stack."""
        if not self._items:
            raise IndexError("Stack is empty")
        return self._items.pop()
    
    def peek(self) -> Optional[T]:
        """Peek at top item without removing."""
        return self._items[-1] if self._items else None
    
    def is_empty(self) -> bool:
        """Check if stack is empty."""
        return len(self._items) == 0
    
    def __iter__(self) -> Iterator[T]:
        """Iterate over stack items."""
        return iter(reversed(self._items))
    
    def __len__(self) -> int:
        """Get stack size."""
        return len(self._items)


# Multiple type parameters
class Pair(Generic[K, V]):
    """Generic pair with two type parameters."""
    
    def __init__(self, key: K, value: V) -> None:
        self.key = key
        self.value = value
    
    def swap(self) -> 'Pair[V, K]':
        """Return a new pair with swapped key and value."""
        return Pair(self.value, self.key)
    
    def to_tuple(self) -> Tuple[K, V]:
        """Convert to tuple."""
        return (self.key, self.value)


# Generic functions
def first(items: List[T]) -> Optional[T]:
    """
    Get first item from list or None if empty.
    
    Generic function with single type parameter.
    """
    return items[0] if items else None


def merge_dicts(dict1: Dict[K, V], dict2: Dict[K, V]) -> Dict[K, V]:
    """
    Merge two dictionaries.
    
    Generic function with two type parameters.
    """
    result: Dict[K, V] = {}
    result.update(dict1)
    result.update(dict2)
    return result


def find_min(items: List[ItemType]) -> Optional[ItemType]:
    """
    Find minimum item using bounded TypeVar.
    
    ItemType must satisfy Comparable protocol.
    """
    if not items:
        return None
    
    min_item = items[0]
    for item in items[1:]:
        if item < min_item:  # Uses Comparable.__lt__
            min_item = item
    return min_item


# Function with callable type
def apply_transform(
    data: List[T],
    transform: Callable[[T], V]
) -> List[V]:
    """
    Apply transformation function to each item.
    
    Uses Callable type hint for the transform parameter.
    """
    return [transform(item) for item in data]


# Overloaded function
@overload
def process(value: int) -> str: ...

@overload
def process(value: str) -> int: ...

@overload
def process(value: List[Any]) -> int: ...

def process(value: Union[int, str, List[Any]]) -> Union[str, int]:
    """
    Overloaded function with multiple signatures.
    
    - int → str (converts to string)
    - str → int (returns length)
    - List → int (returns length)
    """
    if isinstance(value, int):
        return str(value)
    elif isinstance(value, str):
        return len(value)
    else:
        return len(value)


# Complex nested types
ComplexType = Dict[str, List[Tuple[int, Optional[str]]]]


def process_complex(data: ComplexType) -> List[str]:
    """
    Process complex nested type.
    
    Type: Dict[str, List[Tuple[int, Optional[str]]]]
    """
    results: List[str] = []
    for key, tuples in data.items():
        for num, text in tuples:
            if text:
                results.append(f"{key}: {num} - {text}")
    return results


# Dataclass with generics
@dataclass
class Container(Generic[T]):
    """Generic dataclass container."""
    value: T
    metadata: Dict[str, Any]
    
    def get_value(self) -> T:
        """Get contained value."""
        return self.value
    
    def map(self, func: Callable[[T], V]) -> 'Container[V]':
        """Map function over contained value."""
        return Container(func(self.value), self.metadata.copy())
