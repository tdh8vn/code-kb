# python_imports_complex.py
# Tests: Various import styles - absolute, relative, from imports, aliased
#
# EXPECTED RESULTS:
# Imports:
#   - os (absolute import)
#   - sys (absolute import)
#   - json (absolute import)
#   - pathlib.Path (from import)
#   - typing.List, Dict, Optional (multiple from import)
#   - collections.defaultdict (from import with alias)
#   - datetime.datetime as dt (aliased from import)
#   - numpy as np (aliased import) - external
#   - .utils (relative import) - if in package
#   - ..models.User (parent relative import)
#
# Import Usage:
#   - os.path.join (module.attribute.function)
#   - Path.cwd() (imported class method)
#   - json.loads (module.function)
#   - np.array (aliased module.function)
#   - dt.now() (aliased class method)

"""
Complex import patterns for testing import resolution.
Tests absolute, relative, from, and aliased imports.
"""

# Standard library - absolute imports
import os
import sys
import json
import re
from pathlib import Path
from typing import List, Dict, Optional, Union, Any
from collections import defaultdict, Counter
from datetime import datetime as dt
from functools import wraps, partial
from contextlib import contextmanager

# Would be third-party in real project
# import numpy as np
# import pandas as pd

# Relative imports (commented - only work in package context)
# from . import utils
# from .helpers import helper_function
# from ..models import User
# from ...config import settings


def demonstrate_imports() -> Dict[str, Any]:
    """
    Demonstrate usage of various imports.
    
    Returns:
        Dictionary with import usage examples
    """
    results = {}
    
    # os module usage
    current_dir = os.getcwd()  # Call: os.getcwd
    joined_path = os.path.join(current_dir, "test")  # Call: os.path.join
    results["os_path"] = joined_path
    
    # sys module usage
    python_version = sys.version  # Attribute access: sys.version
    results["sys_version"] = python_version
    
    # json module usage
    json_str = json.dumps({"key": "value"})  # Call: json.dumps
    parsed = json.loads(json_str)  # Call: json.loads
    results["json"] = parsed
    
    # pathlib.Path usage
    cwd = Path.cwd()  # Call: Path.cwd
    home = Path.home()  # Call: Path.home
    results["paths"] = {"cwd": str(cwd), "home": str(home)}
    
    # datetime with alias
    now = dt.now()  # Call: datetime.now via alias
    formatted = now.strftime("%Y-%m-%d")  # Call: datetime.strftime
    results["datetime"] = formatted
    
    # collections usage
    counter = Counter(["a", "b", "a", "c", "a"])  # Call: Counter.__init__
    results["counter"] = dict(counter)
    
    dd = defaultdict(list)  # Call: defaultdict.__init__
    dd["key"].append("value")
    results["defaultdict"] = dict(dd)
    
    # re module usage
    pattern = re.compile(r"\d+")  # Call: re.compile
    matches = pattern.findall("test123abc456")  # Call: Pattern.findall
    results["regex"] = matches
    
    return results


def with_decorator_imports():
    """Demonstrate decorator imports."""
    
    @wraps  # Using functools.wraps
    def my_decorator(func):
        def wrapper(*args, **kwargs):
            return func(*args, **kwargs)
        return wrapper
    
    return my_decorator


@contextmanager
def managed_resource():
    """Using contextmanager decorator."""
    resource = {"state": "acquired"}
    try:
        yield resource
    finally:
        resource["state"] = "released"


def type_hints_with_imports(
    items: List[str],
    mapping: Dict[str, int],
    optional_value: Optional[str] = None
) -> Union[List[int], None]:
    """
    Demonstrate type hint imports usage.
    
    Args:
        items: List of strings
        mapping: Dictionary mapping strings to ints
        optional_value: Optional string parameter
        
    Returns:
        List of integers or None
    """
    if not items:
        return None
    
    result: List[int] = []
    for item in items:
        if item in mapping:
            result.append(mapping[item])
    
    return result if result else None
