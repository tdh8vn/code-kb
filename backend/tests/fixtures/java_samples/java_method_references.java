// java_method_references.java
// Tests: Java 8+ Method Reference syntax (REQ-15)
//
// EXPECTED RESULTS - Method Reference Calls:
//
// Method Reference Types:
//   1. Static method reference:    ClassName::staticMethod     → Math::abs
//   2. Instance method reference:  instance::method            → user::getName
//   3. Constructor reference:      ClassName::new              → ArrayList::new
//   4. Type method reference:      Type::instanceMethod        → String::length
//   5. Super method reference:     super::method               → super::toString
//
// staticMethodReference method:
//   Line 45: users.stream() - top-level call
//   Line 46: .map(User::getName) - METHOD REFERENCE → User.getName
//   Line 47: .collect() - chained call
//
// instanceMethodReference method:
//   Line 55: users.stream() - top-level call
//   Line 56: .filter(validator::isValid) - METHOD REFERENCE → validator.isValid
//   Line 57: .collect() - chained call
//
// constructorReference method:
//   Line 65: names.stream() - top-level call
//   Line 66: .map(StringBuilder::new) - CONSTRUCTOR REFERENCE → StringBuilder.<init>
//   Line 67: .collect() - chained call
//
// builtInMethodReference method:
//   Line 75: numbers.stream() - top-level call
//   Line 76: .map(Math::abs) - STATIC METHOD REFERENCE → Math.abs
//   Line 77: .filter(Objects::nonNull) - STATIC METHOD REFERENCE → Objects.nonNull
//   Line 78: .collect() - chained call
//
// typeMethodReference method:
//   Line 86: strings.stream() - top-level call
//   Line 87: .map(String::toUpperCase) - TYPE METHOD REFERENCE → String.toUpperCase
//   Line 88: .collect() - chained call
//
// combinedUsage method:
//   Line 96-101: Multiple method references in chain
//
// Total Method References: 15+
// All should create CALLS relationships

package com.example.codebase;

import java.util.*;
import java.util.stream.*;
import java.util.function.*;

/**
 * Test Java 8+ Method Reference syntax.
 * Critical for REQ-15: Method Reference Support
 */
public class JavaMethodReferencesTest {

    /**
     * Static method reference: ClassName::staticMethod
     */
    public List<String> staticMethodReference(List<User> users) {
        return users.stream()
            .map(User::getName)                    // Method ref: User.getName
            .collect(Collectors.toList());
    }

    /**
     * Instance method reference: instance::method
     */
    public List<User> instanceMethodReference(List<User> users, Validator validator) {
        return users.stream()
            .filter(validator::isValid)            // Method ref: validator.isValid
            .collect(Collectors.toList());
    }

    /**
     * Constructor reference: ClassName::new
     */
    public List<StringBuilder> constructorReference(List<String> names) {
        return names.stream()
            .map(StringBuilder::new)               // Constructor ref: StringBuilder.<init>
            .collect(Collectors.toList());
    }

    /**
     * Built-in static method references
     */
    public List<Integer> builtInMethodReference(List<Integer> numbers) {
        return numbers.stream()
            .map(Math::abs)                        // Static method ref: Math.abs
            .filter(Objects::nonNull)              // Static method ref: Objects.nonNull
            .collect(Collectors.toList());
    }

    /**
     * Type method reference: Type::instanceMethod
     */
    public List<String> typeMethodReference(List<String> strings) {
        return strings.stream()
            .map(String::toUpperCase)              // Type method ref: String.toUpperCase
            .collect(Collectors.toList());
    }

    /**
     * Combined usage with multiple method reference types
     */
    public Map<String, List<User>> combinedUsage(List<User> users) {
        return users.stream()
            .filter(User::isActive)                // Type method ref: User.isActive
            .sorted(Comparator.comparing(User::getName))  // Method ref in comparator
            .collect(Collectors.groupingBy(
                User::getCategory,                 // Grouping by method ref
                Collectors.toList()
            ));
    }

    /**
     * Method reference in forEach
     */
    public void forEachMethodReference(List<String> messages) {
        messages.forEach(System.out::println);     // Instance method ref: PrintStream.println
    }

    /**
     * Method reference with Comparator
     */
    public List<User> sortWithMethodReference(List<User> users) {
        return users.stream()
            .sorted(Comparator.comparing(User::getAge)     // Method ref in comparing
                .thenComparing(User::getName))             // Method ref in thenComparing
            .collect(Collectors.toList());
    }

    /**
     * Method reference in reduce
     */
    public Optional<Integer> reduceWithMethodReference(List<Integer> numbers) {
        return numbers.stream()
            .reduce(Integer::sum);                 // Static method ref: Integer.sum
    }

    /**
     * Method reference with BiFunction
     */
    public List<String> biFunctionMethodReference(List<String> list1, List<String> list2) {
        BiFunction<String, String, String> combiner = String::concat;  // Method ref assignment
        List<String> result = new ArrayList<>();
        for (int i = 0; i < Math.min(list1.size(), list2.size()); i++) {
            result.add(combiner.apply(list1.get(i), list2.get(i)));
        }
        return result;
    }

    /**
     * Method reference in Optional operations
     */
    public String optionalMethodReference(Optional<User> userOpt) {
        return userOpt
            .map(User::getName)                    // Method ref in Optional.map
            .orElseGet(String::new);               // Constructor ref in orElseGet
    }

    /**
     * Array constructor reference
     */
    public String[] arrayConstructorReference(List<String> strings) {
        return strings.stream()
            .toArray(String[]::new);               // Array constructor ref
    }

    /**
     * Super method reference
     */
    public class ChildClass extends ParentClass {
        public Supplier<String> getSuperMethod() {
            return super::toString;                // Super method ref
        }
    }

    /**
     * This method reference
     */
    public Predicate<User> getThisMethodReference() {
        return this::validateUser;                 // This method ref
    }

    private boolean validateUser(User user) {
        return user != null && user.isActive();
    }

    /**
     * Chained method references
     */
    public List<Integer> chainedMethodReferences(List<String> strings) {
        return strings.stream()
            .filter(Objects::nonNull)              // Static method ref
            .map(String::trim)                     // Type method ref
            .filter(s -> !s.isEmpty())             // Lambda (for comparison)
            .map(String::length)                   // Type method ref
            .collect(Collectors.toList());
    }

    /**
     * Method reference with generics
     */
    public <T extends Comparable<T>> List<T> sortWithGenerics(List<T> items) {
        return items.stream()
            .sorted(Comparator.naturalOrder())     // Not a method ref but similar
            .collect(Collectors.toList());
    }

    /**
     * Factory method reference
     */
    public List<User> factoryMethodReference(List<String> names) {
        return names.stream()
            .map(User::create)                     // Static factory method ref
            .collect(Collectors.toList());
    }

    // Stub classes
    static class User {
        public String getName() { return ""; }
        public String getCategory() { return ""; }
        public int getAge() { return 0; }
        public boolean isActive() { return true; }
        public static User create(String name) { return new User(); }
    }

    static class Validator {
        public boolean isValid(User user) { return true; }
    }

    static class ParentClass {
        @Override
        public String toString() { return "parent"; }
    }
}
