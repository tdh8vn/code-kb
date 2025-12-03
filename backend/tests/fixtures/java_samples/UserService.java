// java_constructor_chaining.java
// Tests: Constructor chaining and builder pattern call tracking
//
// EXPECTED RESULTS:
// Definitions:
//   - Class: com.example.builder.User
//   - Class: com.example.builder.UserBuilder
//   - Method: com.example.builder.UserBuilder.withName
//   - Method: com.example.builder.UserBuilder.withEmail
//   - Method: com.example.builder.UserBuilder.withAge
//   - Method: com.example.builder.UserBuilder.build
//   - Class: com.example.builder.UserService
//   - Method: com.example.builder.UserService.createUser
//
// Chained Calls:
//   - createUser → UserBuilder.create() → withName() → withEmail() → withAge() → build()
//   - createDefaultUser → UserBuilder.create() → withDefaults() → build()
//
// Call Chain Resolution:
//   - UserBuilder.create() → returns UserBuilder
//   - withName() → returns UserBuilder (self)
//   - withEmail() → returns UserBuilder (self)
//   - withAge() → returns UserBuilder (self)
//   - build() → returns User

package com.example.builder;

import java.util.ArrayList;
import java.util.List;

public class UserService {
    
    /**
     * Create user with builder pattern - full chain
     */
    public User createUser(String name, String email, int age) {
        // Chained method calls
        User user = UserBuilder.create()
            .withName(name)
            .withEmail(email)
            .withAge(age)
            .addRole("USER")
            .addRole("MEMBER")
            .build();
        
        return user;
    }
    
    /**
     * Create default user
     */
    public User createDefaultUser() {
        return UserBuilder.create()
            .withDefaults()
            .build();
    }
    
    /**
     * Create admin user - mixed chaining
     */
    public User createAdmin(String name, String email) {
        UserBuilder builder = UserBuilder.create();
        builder.withName(name);
        builder.withEmail(email);
        builder.addRole("ADMIN");
        builder.addRole("USER");
        return builder.build();
    }
}

class User {
    private String name;
    private String email;
    private int age;
    private List<String> roles;
    
    User(String name, String email, int age, List<String> roles) {
        this.name = name;
        this.email = email;
        this.age = age;
        this.roles = roles;
    }
    
    public String getName() { return name; }
    public String getEmail() { return email; }
    public int getAge() { return age; }
    public List<String> getRoles() { return roles; }
}

class UserBuilder {
    private String name;
    private String email;
    private int age;
    private List<String> roles = new ArrayList<>();
    
    private UserBuilder() {}
    
    /**
     * Static factory method
     */
    public static UserBuilder create() {
        return new UserBuilder();
    }
    
    /**
     * Fluent setter - returns self for chaining
     */
    public UserBuilder withName(String name) {
        this.name = name;
        return this;
    }
    
    /**
     * Fluent setter - returns self for chaining
     */
    public UserBuilder withEmail(String email) {
        this.email = email;
        return this;
    }
    
    /**
     * Fluent setter - returns self for chaining
     */
    public UserBuilder withAge(int age) {
        this.age = age;
        return this;
    }
    
    /**
     * Add role - returns self for chaining
     */
    public UserBuilder addRole(String role) {
        this.roles.add(role);
        return this;
    }
    
    /**
     * Set defaults - returns self for chaining
     */
    public UserBuilder withDefaults() {
        this.name = "Unknown";
        this.email = "unknown@example.com";
        this.age = 0;
        this.roles.add("GUEST");
        return this;
    }
    
    /**
     * Terminal operation - builds the User
     */
    public User build() {
        validateRequired();
        return new User(name, email, age, new ArrayList<>(roles));
    }
    
    private void validateRequired() {
        if (name == null || email == null) {
            throw new IllegalStateException("Name and email are required");
        }
    }
}
