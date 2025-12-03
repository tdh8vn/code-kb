// java_generics_nested.java
// Tests: Nested generic type tracking (Map<String, List<User>>, Optional<List<String>>)
//
// EXPECTED RESULTS:
// Definitions:
//   - Class: com.example.nested.GroupService
//   - Method: com.example.nested.GroupService.getUsersInGroup
//   - Method: com.example.nested.GroupService.getFirstUserInGroup
//   - Method: com.example.nested.GroupService.getAllGroupNames
//
// Types:
//   - groupUsers: Map<String, List<User>>
//   - users: List<User>
//   - firstUser: Optional<User>
//   - groupNames: Set<String>
//
// Calls:
//   - getUsersInGroup → groupUsers.get
//   - getFirstUserInGroup → users.stream().findFirst()
//   - getAllGroupNames → groupUsers.keySet()

package com.example.nested;

import java.util.*;
import java.util.stream.Collectors;

public class GroupService {
    private Map<String, List<User>> groupUsers = new HashMap<>();
    private Map<Integer, Map<String, User>> nestedMap = new HashMap<>();
    
    /**
     * Get all users in a specific group
     */
    public List<User> getUsersInGroup(String groupName) {
        List<User> users = groupUsers.get(groupName);
        return users != null ? users : Collections.emptyList();
    }
    
    /**
     * Get first user in a group (if exists)
     */
    public Optional<User> getFirstUserInGroup(String groupName) {
        List<User> users = getUsersInGroup(groupName);
        Optional<User> firstUser = users.stream().findFirst();
        return firstUser;
    }
    
    /**
     * Get all group names
     */
    public Set<String> getAllGroupNames() {
        Set<String> groupNames = groupUsers.keySet();
        return groupNames;
    }
    
    /**
     * Complex nested generic access
     */
    public User getNestedUser(Integer key, String userId) {
        Map<String, User> innerMap = nestedMap.get(key);
        if (innerMap != null) {
            return innerMap.get(userId);
        }
        return null;
    }
}

class User {
    private String id;
    private String name;
    
    public String getId() { return id; }
    public String getName() { return name; }
}
