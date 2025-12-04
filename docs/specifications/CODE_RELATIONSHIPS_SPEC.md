# Code Relationships Specification

**Document Version**: 1.0
**Last Updated**: 2024-12-04
**Status**: Draft

## 📋 Overview

This document provides a comprehensive taxonomy of relationships between code entities across different programming languages. These relationships are fundamental to building an accurate code knowledge graph that captures the semantic structure of codebases.

## 🎯 Purpose

- **Graph Schema Design**: Define all relationship types needed in FalkorDB
- **Parser Implementation**: Guide extractor development for relationship detection
- **Query Support**: Enable sophisticated code queries based on relationships
- **Cross-Language Analysis**: Understand relationship patterns across languages

---

## 1. INHERITANCE RELATIONSHIPS 🧬

### 1.1 Class Inheritance

**Relationship**: `INHERITS`

**Languages**: Java, Python, C++, C#, TypeScript, Ruby, PHP

**Properties**:
- `inheritance_type`: "single" | "multiple" | "virtual"
- `access_modifier`: "public" | "private" | "protected" (C++ only)
- `is_virtual`: boolean (C++ virtual inheritance)

#### Examples:

**Java**:
```java
class Dog extends Animal { }              // INHERITS
abstract class Vehicle { }
class Car extends Vehicle { }             // INHERITS (from abstract)
```

**Python**:
```python
class Dog(Animal):                        # INHERITS
    pass

class Amphibian(LandAnimal, WaterAnimal): # INHERITS (multiple)
    pass

class MyClass(Base, Mixin):               # INHERITS + MIXES_IN
    pass
```

**C++**:
```cpp
class Derived : public Base { };          // INHERITS (public)
class PrivateDerived : private Base { };  // INHERITS (private)
class C : public A, public B { };         // INHERITS (multiple)
class D : virtual public A { };           // INHERITS (virtual - diamond problem)
```

**TypeScript**:
```typescript
class Dog extends Animal { }              // INHERITS
```

### 1.2 Interface Inheritance

**Relationship**: `EXTENDS_INTERFACE`

**Languages**: Java, TypeScript, C#

```java
interface B extends A { }                 // EXTENDS_INTERFACE
interface C extends A, B { }              // EXTENDS_INTERFACE (multiple)
```

### 1.3 Trait/Protocol Inheritance

**Relationship**: `EXTENDS_TRAIT`

**Languages**: Rust, Scala, PHP

```rust
trait B: A { }                            // EXTENDS_TRAIT
trait C: A + B { }                        // EXTENDS_TRAIT (multiple bounds)
```

---

## 2. IMPLEMENTATION RELATIONSHIPS 📋

### 2.1 Interface Implementation

**Relationship**: `IMPLEMENTS`

**Languages**: Java, C#, TypeScript, Go (implicit), PHP

**Properties**:
- `is_explicit`: boolean
- `implementation_type`: "explicit" | "implicit" | "anonymous"

#### Examples:

**Java**:
```java
class MyClass implements Runnable, Serializable { }  // IMPLEMENTS (multiple)

// Anonymous class
Runnable r = new Runnable() {             // IMPLEMENTS (anonymous)
    public void run() { }
};

// Lambda (functional interface)
Runnable r = () -> { };                   // IMPLEMENTS (lambda)
```

**C#**:
```csharp
class MyClass : IDisposable, IComparable { }  // IMPLEMENTS

// Explicit interface implementation
void IDisposable.Dispose() { }             // IMPLEMENTS (explicit)
```

**Go** (Implicit):
```go
// Any type with Read method implicitly implements Reader
type MyReader struct { }
func (r MyReader) Read(p []byte) (n int, err error) { }
// Implicitly: MyReader IMPLEMENTS Reader
```

### 2.2 Trait Implementation

**Relationship**: `IMPLEMENTS_TRAIT`

**Languages**: Rust, Scala

**Properties**:
- `has_generic_params`: boolean
- `trait_bounds`: array of trait names

```rust
impl Display for Circle { }                // IMPLEMENTS_TRAIT
impl<T: Clone> MyTrait for MyType<T> { }  // IMPLEMENTS_TRAIT (with bounds)
```

### 2.3 Protocol Conformance

**Relationship**: `CONFORMS_TO`

**Languages**: Python (3.8+), Swift

```python
# Structural subtyping
class MyClass:                             # CONFORMS_TO Drawable (structural)
    def draw(self) -> None:
        pass
```

---

## 3. COMPOSITION & AGGREGATION 🧩

### 3.1 Composition (Strong Ownership)

**Relationship**: `COMPOSES`

**Languages**: All OOP languages

**Properties**:
- `multiplicity`: "one" | "many"
- `is_nullable`: boolean
- `lifecycle`: "managed" | "shared"

```java
class Car {
    private Engine engine = new Engine();  // COMPOSES Engine
}
```

### 3.2 Aggregation (Weak Ownership)

**Relationship**: `AGGREGATES`

```java
class Department {
    private List<Employee> employees;      // AGGREGATES Employee
}
```

### 3.3 Association

**Relationship**: `ASSOCIATES_WITH`

```java
class Student {
    private List<Course> enrolledCourses;  // ASSOCIATES_WITH Course
}
```

---

## 4. DEPENDENCY RELATIONSHIPS 🔗

### 4.1 Type Dependency

**Relationship**: `USES_TYPE`

**Properties**:
- `usage_context`: "parameter" | "return_type" | "local_variable" | "field" | "generic_param"
- `is_nullable`: boolean

```java
// Parameter dependency
void process(Database db) { }              // USES_TYPE Database (parameter)

// Return type dependency
UserService getUserService() { }           // USES_TYPE UserService (return)

// Field dependency
private Connection connection;             // USES_TYPE Connection (field)

// Generic parameter
class Box<T extends Number> { }            // USES_TYPE Number (bound)
```

### 4.2 Exception Dependency

**Relationship**: `THROWS`

```java
void method() throws IOException, SQLException { }  // THROWS IOException, SQLException
```

### 4.3 Annotation/Decorator Dependency

**Relationship**: `ANNOTATED_WITH`

**Properties**:
- `annotation_params`: map of parameter values

**Java**:
```java
@Controller                                // ANNOTATED_WITH Controller
@RequestMapping("/api")                    // ANNOTATED_WITH RequestMapping
class MyController {
    @Autowired                             // ANNOTATED_WITH Autowired
    private UserService userService;
}
```

**Python**:
```python
@staticmethod                              # ANNOTATED_WITH staticmethod
@cache                                     # ANNOTATED_WITH cache
def method():
    pass
```

### 4.4 Import Dependency

**Relationship**: `IMPORTS`

**Properties**:
- `import_type`: "module" | "class" | "function" | "wildcard" | "static"
- `alias`: string (if aliased)
- `is_relative`: boolean

**Python**:
```python
import math                                # IMPORTS math
from os.path import join                   # IMPORTS join (from os.path)
from ..parent import something             # IMPORTS something (relative)
import numpy as np                         # IMPORTS numpy (aliased as np)
```

**Java**:
```java
import java.util.List;                     // IMPORTS List
import com.example.model.*;                // IMPORTS com.example.model (wildcard)
import static java.lang.Math.PI;          // IMPORTS PI (static)
```

---

## 5. CALL RELATIONSHIPS 📞

### 5.1 Function/Method Call

**Relationship**: `CALLS`

**Properties**:
- `call_type`: "direct" | "virtual" | "interface" | "static" | "dynamic"
- `is_async`: boolean
- `call_site_line`: integer
- `is_recursive`: boolean

```java
void caller() {
    process();                             // CALLS process
    obj.method();                          // CALLS method (virtual)
    ClassName.staticMethod();              // CALLS staticMethod (static)
}
```

### 5.2 Constructor Call

**Relationship**: `INSTANTIATES`

```java
void method() {
    User user = new User();                // INSTANTIATES User
}
```

### 5.3 Super/Parent Call

**Relationship**: `CALLS_SUPER`

```python
def method(self):
    super().method()                       # CALLS_SUPER method
```

### 5.4 Callback/Higher-Order Function

**Relationship**: `PASSES_CALLBACK`

```javascript
function process(callback) {               // PASSES_CALLBACK
    callback();
}

list.forEach(item => process(item));      // PASSES_CALLBACK to forEach
```

---

## 6. OVERRIDE & OVERLOAD RELATIONSHIPS ♻️

### 6.1 Method Override

**Relationship**: `OVERRIDES`

**Properties**:
- `is_virtual`: boolean
- `is_abstract_implementation`: boolean
- `access_modifier`: string

```java
@Override
public void method() { }                   // OVERRIDES method (from parent)

// C++
virtual void method() override { }         // OVERRIDES method
```

### 6.2 Method Overload

**Relationship**: `OVERLOADS`

**Properties**:
- `parameter_signature`: string

```java
void print(int x) { }                      // Original
void print(String s) { }                   // OVERLOADS print
void print(int x, int y) { }              // OVERLOADS print
```

### 6.3 Operator Overloading

**Relationship**: `OVERLOADS_OPERATOR`

```cpp
MyClass operator+(const MyClass& other) { } // OVERLOADS_OPERATOR +
```

---

## 7. GENERIC/TEMPLATE RELATIONSHIPS 🎭

### 7.1 Generic Type Parameter

**Relationship**: `HAS_TYPE_PARAMETER`

**Properties**:
- `parameter_name`: string
- `parameter_index`: integer
- `has_bounds`: boolean

```java
class Box<T> { }                           // HAS_TYPE_PARAMETER T
class Pair<K, V> { }                       // HAS_TYPE_PARAMETER K, V
```

### 7.2 Generic Bound/Constraint

**Relationship**: `BOUNDED_BY`

```java
class NumberBox<T extends Number> { }      // T BOUNDED_BY Number

// Multiple bounds
class Box<T extends Comparable & Serializable> { }
// T BOUNDED_BY Comparable, Serializable
```

### 7.3 Generic Instantiation

**Relationship**: `INSTANTIATES_GENERIC`

```java
List<String> names = new ArrayList<>();    // INSTANTIATES_GENERIC List<String>
```

### 7.4 Template Specialization

**Relationship**: `SPECIALIZES`

```cpp
template<typename T>
class Container { };

template<>
class Container<int> { };                  // SPECIALIZES Container<int>
```

---

## 8. CONTAINMENT RELATIONSHIPS 📦

### 8.1 Package/Module Contains

**Relationship**: `CONTAINS`

**From**: Package/Module
**To**: Class/Function/Module

```java
package com.example.service;               // Package CONTAINS classes
```

### 8.2 Class Contains Member

**Relationship**: `DEFINES`

**From**: Class
**To**: Method/Field/Constructor

**Properties**:
- `access_modifier`: "public" | "private" | "protected" | "package"
- `is_static`: boolean
- `definition_order`: integer

```java
class MyClass {
    private int field;                     // MyClass DEFINES field
    public void method() { }               // MyClass DEFINES method
}
```

### 8.3 Nested Class

**Relationship**: `NESTED_IN`

**Properties**:
- `nesting_type`: "static" | "inner" | "local" | "anonymous"

```java
class Outer {
    static class StaticNested { }          // StaticNested NESTED_IN Outer (static)
    class Inner { }                        // Inner NESTED_IN Outer (inner)
}
```

### 8.4 Method Contains Local Variable

**Relationship**: `DECLARES_LOCAL`

```java
void method() {
    int x = 10;                            // method DECLARES_LOCAL x
}
```

---

## 9. DELEGATION & PROXY 🎭

### 9.1 Delegation

**Relationship**: `DELEGATES_TO`

```java
class A {
    private B delegate = new B();          // A DELEGATES_TO B
    void method() {
        delegate.method();
    }
}
```

### 9.2 Proxy Pattern

**Relationship**: `PROXIES`

```java
class ServiceProxy implements Service {
    private Service real;                  // ServiceProxy PROXIES Service
}
```

---

## 10. MODULE/NAMESPACE RELATIONSHIPS 📚

### 10.1 Module Membership

**Relationship**: `BELONGS_TO_MODULE`

```python
# In module utils.py
def helper():                              # helper BELONGS_TO_MODULE utils
    pass
```

### 10.2 Namespace Usage

**Relationship**: `USES_NAMESPACE`

```cpp
using namespace std;                       // USES_NAMESPACE std
```

### 10.3 Package Export

**Relationship**: `EXPORTS`

**Languages**: JavaScript/TypeScript, Python

```typescript
export class MyClass { }                   // Module EXPORTS MyClass
export function myFunc() { }               // Module EXPORTS myFunc
```

---

## 11. SPECIAL LANGUAGE FEATURES 🔧

### 11.1 Extension Methods (C#, Kotlin)

**Relationship**: `EXTENDS_WITH_METHOD`

```csharp
public static class StringExtensions {
    public static bool IsEmpty(this string str) { }
    // EXTENDS_WITH_METHOD String
}
```

### 11.2 Mixin (Python, Ruby)

**Relationship**: `MIXES_IN`

```python
class LoggableMixin:
    pass

class MyClass(BaseClass, LoggableMixin):   # MyClass MIXES_IN LoggableMixin
    pass
```

### 11.3 Friend Relationship (C++)

**Relationship**: `FRIEND_OF`

```cpp
class A {
    friend class B;                        // B FRIEND_OF A
    friend void func(A& a);                // func FRIEND_OF A
};
```

### 11.4 Aspect (AOP)

**Relationship**: `ADVISES`

```java
@Aspect
class LoggingAspect {
    @Before("execution(* com.example.service.*.*(..))")
    void logBefore() { }
    // LoggingAspect ADVISES com.example.service.*
}
```

---

## 12. TYPE ALIAS & TYPEDEF 🏷️

### 12.1 Type Alias

**Relationship**: `ALIASES`

**C++**:
```cpp
typedef std::vector<int> IntList;          // IntList ALIASES std::vector<int>
using IntList = std::vector<int>;          // IntList ALIASES std::vector<int>
```

**TypeScript**:
```typescript
type Point = { x: number, y: number };     // Point ALIASES object type
type ID = string | number;                 // ID ALIASES union type
```

### 12.2 Union Type

**Relationship**: `UNION_OF`

```typescript
type Result = Success | Error;             // Result UNION_OF Success, Error
```

### 12.3 Intersection Type

**Relationship**: `INTERSECTION_OF`

```typescript
type Employee = Person & Worker;           // Employee INTERSECTION_OF Person, Worker
```

---

## 13. PROPERTY & ACCESSOR RELATIONSHIPS 🎛️

### 13.1 Property Backing

**Relationship**: `BACKED_BY`

```csharp
private int _age;
public int Age {                           // Age BACKED_BY _age
    get { return _age; }
    set { _age = value; }
}
```

### 13.2 Property Decorator

**Relationship**: `PROPERTY_OF`

```python
@property
def age(self):                             # age PROPERTY_OF class
    return self._age
```

---

## 14. MACRO & METAPROGRAMMING 🔮

### 14.1 Macro Expansion

**Relationship**: `EXPANDS_MACRO`

```rust
#[derive(Debug, Clone)]                    // EXPANDS_MACRO Debug, Clone
struct Point { }
```

### 14.2 Macro Definition Usage

**Relationship**: `USES_MACRO`

```c
#define MAX(a, b) ((a) > (b) ? (a) : (b))

int result = MAX(x, y);                    // USES_MACRO MAX
```

---

## 15. ENUM RELATIONSHIPS 🎲

### 15.1 Enum Implements

**Relationship**: `ENUM_IMPLEMENTS`

```java
enum Status implements Comparable<Status> { // Status ENUM_IMPLEMENTS Comparable
    ACTIVE, INACTIVE
}
```

### 15.2 Enum Variant

**Relationship**: `HAS_VARIANT`

```rust
enum Result {
    Ok(T),                                 // Result HAS_VARIANT Ok
    Err(E),                                // Result HAS_VARIANT Err
}
```

---

## 📊 RELATIONSHIP SUMMARY TABLE

| Relationship Type | From | To | Languages | Priority |
|------------------|------|-----|-----------|----------|
| `INHERITS` | Class | Class | Java, Python, C++, C#, TypeScript | HIGH |
| `IMPLEMENTS` | Class | Interface | Java, C#, TypeScript, Go | HIGH |
| `IMPLEMENTS_TRAIT` | Type | Trait | Rust, Scala | HIGH |
| `CONTAINS` | Package/Module | Class/Function | All | HIGH |
| `DEFINES` | Class | Method/Field | All OOP | HIGH |
| `CALLS` | Function | Function | All | CRITICAL |
| `USES_TYPE` | Function/Field | Type | All | HIGH |
| `IMPORTS` | Module | Module/Class | All | HIGH |
| `OVERRIDES` | Method | Method | Java, Python, C++, C# | MEDIUM |
| `ANNOTATED_WITH` | Any | Annotation | Java, Python, C# | MEDIUM |
| `THROWS` | Function | Exception | Java, C++, C# | MEDIUM |
| `NESTED_IN` | Class | Class | Java, C++, Python | MEDIUM |
| `DELEGATES_TO` | Class | Class | All OOP | LOW |
| `FRIEND_OF` | Class | Class/Function | C++ | LOW |
| `MIXES_IN` | Class | Mixin | Python, Ruby | LOW |
| `EXTENDS_INTERFACE` | Interface | Interface | Java, TypeScript | MEDIUM |
| `BOUNDED_BY` | TypeParam | Type | Java, Rust, C++ | MEDIUM |
| `OVERLOADS` | Method | Method | Java, C++, C# | LOW |
| `AGGREGATES` | Class | Class | All OOP | LOW |
| `ASSOCIATES_WITH` | Class | Class | All OOP | LOW |

---

## 🎯 IMPLEMENTATION PRIORITIES

### Phase 1: Core Relationships (P2-009 to P2-012)
- ✅ `CONTAINS` (Module → Function/Class)
- ✅ `DEFINES` (Class → Method/Field)
- 🔄 `CALLS` (Function → Function)
- 🔄 `IMPORTS` (Module → Module)
- 🔄 `INHERITS` (Class → Class)
- 🔄 `IMPLEMENTS` (Class → Interface)

### Phase 2: Type System (P2-013)
- `USES_TYPE` (Function → Type)
- `RETURNS` (Function → Type)
- `BOUNDED_BY` (TypeParam → Type)

### Phase 3: Advanced Relationships (Future)
- `OVERRIDES` (Method → Method)
- `THROWS` (Function → Exception)
- `ANNOTATED_WITH` (Any → Annotation)
- `DELEGATES_TO` (Class → Class)
- `NESTED_IN` (Class → Class)

### Phase 4: Language-Specific (Future)
- `IMPLEMENTS_TRAIT` (Rust)
- `FRIEND_OF` (C++)
- `MIXES_IN` (Python)
- `EXTENDS_WITH_METHOD` (C#, Kotlin)

---

## 🔍 DETECTION STRATEGIES

### Static Analysis
- **AST Traversal**: Parse syntax trees to detect relationships
- **Symbol Resolution**: Resolve qualified names for cross-file relationships
- **Type Inference**: Infer types for untyped languages

### Heuristics
- **Naming Conventions**: Detect patterns (e.g., `IInterface`, `AbstractBase`)
- **File Structure**: Infer package relationships from directory layout
- **Import Analysis**: Build dependency graph from imports

### Cross-File Resolution
- **Function Registry**: O(k) lookup for qualified names
- **Simple Name Lookup**: Map simple names to qualified names
- **Module Resolution**: Resolve imports to actual modules

---

## 📚 REFERENCES

### Specifications
- [DATABASE_SCHEMA_SPEC.md](./DATABASE_SCHEMA_SPEC.md) - Graph schema definition
- [STATIC_ANALYSIS_SPECIFICATION.md](./STATIC_ANALYSIS_SPECIFICATION.md) - Parsing algorithms
- [SPECIAL_METHOD_CALLS_ANALYSIS.md](./SPECIAL_METHOD_CALLS_ANALYSIS.md) - Complex call patterns

### Implementation
- `backend/src/parsers/definition_processor.rs` - Definition extraction
- `backend/src/parsers/call_processor.rs` - Call relationship detection (P2-012)
- `backend/src/parsers/import_processor.rs` - Import resolution (P2-010)

---

## 📝 NOTES

1. **Relationship Properties**: All relationships should store metadata (line numbers, access modifiers, etc.)
2. **Bidirectional**: Some relationships may need reverse edges for efficient queries
3. **Transitive Closure**: Consider computing transitive relationships (e.g., indirect inheritance)
4. **Performance**: Index frequently queried relationships in FalkorDB
5. **Evolution**: This spec will evolve as new relationship patterns are discovered

---

**Document Status**: This is a living document that will be updated as implementation progresses.

**Last Review**: 2024-12-04
