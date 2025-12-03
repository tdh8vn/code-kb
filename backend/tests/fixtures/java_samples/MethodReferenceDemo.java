// java_method_reference.java
// Tests: Method reference resolution (Class::method, instance::method, Class::new)
//
// EXPECTED RESULTS:
// Definitions:
//   - Class: com.example.refs.MethodReferenceDemo
//   - Method: com.example.refs.MethodReferenceDemo.staticMethodRef
//   - Method: com.example.refs.MethodReferenceDemo.instanceMethodRef
//   - Method: com.example.refs.MethodReferenceDemo.constructorRef
//   - Method: com.example.refs.MethodReferenceDemo.boundMethodRef
//
// Method References:
//   - String::length → java.lang.String.length
//   - System.out::println → java.io.PrintStream.println
//   - User::new → com.example.refs.User.<init>
//   - this::processUser → com.example.refs.MethodReferenceDemo.processUser
//   - users::add → java.util.List.add
//
// Calls (inside lambdas resolved from method refs):
//   - staticMethodRef → strings.stream().map().forEach()
//   - instanceMethodRef → users.forEach()
//   - constructorRef → names.stream().map().collect()

package com.example.refs;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.function.Function;
import java.util.function.Supplier;
import java.util.stream.Collectors;

public class MethodReferenceDemo {
    private List<User> users = new ArrayList<>();
    
    /**
     * Static method reference: Class::staticMethod
     */
    public void staticMethodRef() {
        List<String> strings = Arrays.asList("one", "two", "three");
        
        // Method reference to static method
        List<Integer> lengths = strings.stream()
            .map(String::length)  // REF: java.lang.String.length
            .collect(Collectors.toList());
        
        // Method reference to static method of another class
        strings.forEach(System.out::println);  // REF: java.io.PrintStream.println
    }
    
    /**
     * Instance method reference: instance::method
     */
    public void instanceMethodRef() {
        // Reference to instance method of current object
        users.forEach(this::processUser);  // REF: this.processUser
        
        // Reference to instance method on a specific object
        List<String> names = new ArrayList<>();
        users.stream()
            .map(User::getName)  // REF: User.getName
            .forEach(names::add);  // REF: names.add
    }
    
    /**
     * Constructor reference: Class::new
     */
    public void constructorRef() {
        List<String> names = Arrays.asList("Alice", "Bob", "Charlie");
        
        // Constructor reference
        List<User> newUsers = names.stream()
            .map(User::new)  // REF: User.<init>(String)
            .collect(Collectors.toList());
        
        // Supplier with constructor reference
        Supplier<User> userFactory = User::new;  // REF: User.<init>()
        User user = userFactory.get();
    }
    
    /**
     * Bound method reference
     */
    public void boundMethodRef() {
        String prefix = "Hello, ";
        
        // Bound instance method reference
        Function<String, String> greeter = prefix::concat;  // REF: String.concat
        String greeting = greeter.apply("World");
    }
    
    private void processUser(User user) {
        System.out.println("Processing: " + user.getName());
    }
}

class User {
    private String name;
    
    public User() {
        this.name = "Unknown";
    }
    
    public User(String name) {
        this.name = name;
    }
    
    public String getName() {
        return name;
    }
}
