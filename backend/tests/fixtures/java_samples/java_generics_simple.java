// java_generics_simple.java
// Tests: Basic generic type tracking (List<User>, Map<String, User>)
//
// EXPECTED RESULTS:
// Definitions:
//   - Class: com.example.UserService
//   - Method: com.example.UserService.processUsers
//   - Method: com.example.UserService.findUserById
//   - Method: com.example.UserService.addUser
//
// Calls:
//   - processUsers → users.get (line 23)
//   - findUserById → userMap.get (line 30)
//   - addUser → users.add (line 36)
//   - addUser → userMap.put (line 37)
//
// Types:
//   - users: List<User>
//   - userMap: Map<String, User>
//   - firstUser: User
//   - foundUser: User

package com.example;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

public class UserService {
    private List<User> users = new ArrayList<>();
    private Map<String, User> userMap = new HashMap<>();
    
    public void processUsers() {
        // Get first user from list
        User firstUser = users.get(0);  // Should resolve: User
        System.out.println(firstUser.getName());
    }
    
    public User findUserById(String id) {
        // Get user from map
        User foundUser = userMap.get(id);  // Should resolve: User
        return foundUser;
    }
    
    public void addUser(User user) {
        users.add(user);
        userMap.put(user.getId(), user);
    }
}

class User {
    private String id;
    private String name;
    
    public String getId() {
        return id;
    }
    
    public String getName() {
        return name;
    }
}
