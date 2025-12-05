// java_stream_api.java
// Tests: Java Stream API lambdas and anonymous classes with nested calls (REQ-16)
//
// EXPECTED RESULTS - Callback Body Calls:
//
// filterActiveUsers method:
//   Line 31: users.stream() - top-level call
//   Line 32: .filter() - chained call
//   Line 32 (lambda): user.isActive() - CALLBACK BODY CALL
//   Line 33: .collect() - chained call
//
// mapToUserNames method:
//   Line 43: users.stream() - top-level call
//   Line 44: .map() - chained call
//   Line 44 (lambda): user.getName() - CALLBACK BODY CALL
//   Line 45: .collect() - chained call
//
// complexStreamChain method:
//   Line 57: data.stream() - top-level call
//   Line 58: .filter() - chained call
//   Line 58 (lambda): item.isValid() - CALLBACK BODY CALL
//   Line 59: .map() - chained call
//   Line 59 (lambda): transform(item) - CALLBACK BODY CALL
//   Line 60: .sorted() - chained call
//   Line 60 (lambda): a.getPriority() - CALLBACK BODY CALL
//   Line 60 (lambda): b.getPriority() - CALLBACK BODY CALL
//   Line 61: .limit() - chained call
//   Line 62: .forEach() - chained call
//   Line 62 (lambda): process(item) - CALLBACK BODY CALL
//
// nestedStreamOperations method:
//   Line 75: categories.stream() - top-level call
//   Line 76: .flatMap() - chained call
//   Line 77 (flatMap lambda): cat.getProducts().stream() - CALLBACK BODY CALL
//   Line 78 (flatMap lambda): .filter() - CALLBACK BODY CALL
//   Line 78 (filter lambda): p.inStock() - NESTED CALLBACK BODY CALL
//   Line 79 (flatMap lambda): .map() - CALLBACK BODY CALL
//   Line 79 (map lambda): enrichProduct(p) - NESTED CALLBACK BODY CALL
//   Line 81: .collect() - chained call
//
// reduceWithLambda method:
//   Line 92: numbers.stream() - top-level call
//   Line 93: .reduce() - chained call
//   Line 93 (lambda): calculateSum(acc, num) - CALLBACK BODY CALL
//   Line 94: .orElse() - chained call
//
// anonymousClassCallback method:
//   Line 106: new Runnable() - object creation
//   Line 107 (run method): processData() - CALLBACK BODY CALL (in anonymous class)
//   Line 108 (run method): cleanup() - CALLBACK BODY CALL (in anonymous class)
//   Line 110: executor.submit() - top-level call
//
// Total Callback Body Calls: 25+
// Nesting Levels: Up to 3 (flatMap -> filter/map -> method call)

package com.example.codebase;

import java.util.*;
import java.util.stream.*;
import java.util.function.*;
import java.util.concurrent.*;

/**
 * Test Java Stream API lambdas and anonymous classes.
 * Critical for REQ-16: Callback Body Call Tracking
 */
public class JavaStreamApiTest {

    /**
     * Simple stream filter with lambda
     */
    public List<User> filterActiveUsers(List<User> users) {
        return users.stream()
            .filter(user -> user.isActive())              // Call: user.isActive()
            .collect(Collectors.toList());
    }

    /**
     * Simple stream map with lambda
     */
    public List<String> mapToUserNames(List<User> users) {
        return users.stream()
            .map(user -> user.getName())                  // Call: user.getName()
            .collect(Collectors.toList());
    }

    /**
     * Complex stream chain with multiple lambdas
     */
    public void complexStreamChain(List<Item> data) {
        data.stream()
            .filter(item -> item.isValid())               // Call: item.isValid()
            .map(item -> transform(item))                 // Call: transform()
            .sorted((a, b) -> a.getPriority() - b.getPriority())  // Calls: a.getPriority(), b.getPriority()
            .limit(10)
            .forEach(item -> process(item));              // Call: process()
    }

    /**
     * Nested stream operations (flatMap with filter and map)
     */
    public List<Product> nestedStreamOperations(List<Category> categories) {
        return categories.stream()
            .flatMap(cat -> {                             // flatMap lambda
                return cat.getProducts().stream()         // Calls: cat.getProducts(), .stream()
                    .filter(p -> p.inStock())             // Call: p.inStock()
                    .map(p -> enrichProduct(p));          // Call: enrichProduct()
            })
            .collect(Collectors.toList());
    }

    /**
     * Reduce with lambda callback
     */
    public int reduceWithLambda(List<Integer> numbers) {
        return numbers.stream()
            .reduce(0, (acc, num) -> calculateSum(acc, num))  // Call: calculateSum()
            .orElse(0);
    }

    /**
     * Anonymous class with method calls in body
     */
    public void anonymousClassCallback(ExecutorService executor) {
        Runnable task = new Runnable() {
            @Override
            public void run() {
                processData();                            // Call: processData()
                cleanup();                                // Call: cleanup()
            }
        };
        executor.submit(task);
    }

    /**
     * Stream with multiple intermediate operations
     */
    public Map<String, List<Order>> groupOrdersByStatus(List<Order> orders) {
        return orders.stream()
            .filter(order -> order.isValid())             // Call: order.isValid()
            .collect(Collectors.groupingBy(
                order -> order.getStatus()                // Call: order.getStatus()
            ));
    }

    /**
     * Stream with peek (debugging)
     */
    public List<User> processWithLogging(List<User> users) {
        return users.stream()
            .peek(user -> logUser(user))                  // Call: logUser()
            .filter(user -> user.getAge() > 18)           // Call: user.getAge()
            .map(user -> {                                // map lambda with block
                String name = user.getName();             // Call: user.getName()
                String email = user.getEmail();           // Call: user.getEmail()
                return createDTO(name, email);            // Call: createDTO()
            })
            .collect(Collectors.toList());
    }

    /**
     * findFirst and findAny with lambda
     */
    public Optional<User> findUserByCriteria(List<User> users, Predicate<User> criteria) {
        return users.stream()
            .filter(user -> matchCriteria(user, criteria))  // Call: matchCriteria()
            .findFirst();
    }

    /**
     * anyMatch, allMatch, noneMatch with lambdas
     */
    public boolean validateUsers(List<User> users) {
        boolean hasActive = users.stream()
            .anyMatch(user -> user.isActive());           // Call: user.isActive()

        boolean allValid = users.stream()
            .allMatch(user -> validateUser(user));        // Call: validateUser()

        boolean noneBlocked = users.stream()
            .noneMatch(user -> user.isBlocked());         // Call: user.isBlocked()

        return hasActive && allValid && noneBlocked;
    }

    /**
     * Distinct and sorted with comparator
     */
    public List<Product> sortedUniqueProducts(List<Product> products) {
        return products.stream()
            .distinct()
            .sorted((p1, p2) -> {                         // comparator lambda
                int priority1 = p1.getPriority();         // Call: p1.getPriority()
                int priority2 = p2.getPriority();         // Call: p2.getPriority()
                return compareValues(priority1, priority2);  // Call: compareValues()
            })
            .collect(Collectors.toList());
    }

    /**
     * Parallel stream with lambda
     */
    public List<Result> parallelProcessing(List<Data> dataset) {
        return dataset.parallelStream()
            .filter(data -> data.isValid())               // Call: data.isValid()
            .map(data -> {                                // map lambda with block
                Result result = processData(data);        // Call: processData()
                enrichResult(result);                     // Call: enrichResult()
                return result;
            })
            .collect(Collectors.toList());
    }

    /**
     * toArray with generator lambda
     */
    public User[] convertToArray(List<User> users) {
        return users.stream()
            .filter(user -> user.isActive())              // Call: user.isActive()
            .toArray(size -> new User[size]);             // Generator lambda (no call)
    }

    /**
     * reduce with identity and combiner
     */
    public int complexReduce(List<Order> orders) {
        return orders.stream()
            .map(order -> order.getTotal())               // Call: order.getTotal()
            .reduce(0,
                (sum, total) -> add(sum, total),          // accumulator: Call: add()
                (sum1, sum2) -> combine(sum1, sum2)       // combiner: Call: combine()
            );
    }

    /**
     * Collectors.partitioningBy with lambda predicate
     */
    public Map<Boolean, List<Product>> partitionByStock(List<Product> products) {
        return products.stream()
            .collect(Collectors.partitioningBy(
                product -> product.inStock()              // Call: product.inStock()
            ));
    }

    /**
     * Collectors.mapping with nested lambda
     */
    public Map<String, List<String>> mapCategoryToProductNames(List<Product> products) {
        return products.stream()
            .collect(Collectors.groupingBy(
                product -> product.getCategory(),         // Call: product.getCategory()
                Collectors.mapping(
                    product -> product.getName(),         // Call: product.getName()
                    Collectors.toList()
                )
            ));
    }

    /**
     * takeWhile and dropWhile (Java 9+)
     */
    public List<Order> recentOrders(List<Order> orders) {
        return orders.stream()
            .sorted((o1, o2) -> o1.getDate().compareTo(o2.getDate()))  // Calls: o1.getDate(), o2.getDate(), compareTo()
            .takeWhile(order -> order.isRecent())         // Call: order.isRecent()
            .collect(Collectors.toList());
    }

    /**
     * flatMap with Optional
     */
    public List<Address> getAllAddresses(List<User> users) {
        return users.stream()
            .map(user -> user.getAddress())               // Call: user.getAddress()
            .filter(opt -> opt.isPresent())               // Call: opt.isPresent()
            .map(opt -> opt.get())                        // Call: opt.get()
            .collect(Collectors.toList());
    }

    /**
     * Anonymous Comparator class
     */
    public void sortWithAnonymousComparator(List<Product> products) {
        Collections.sort(products, new Comparator<Product>() {
            @Override
            public int compare(Product p1, Product p2) {
                int price1 = p1.getPrice();               // Call: p1.getPrice()
                int price2 = p2.getPrice();               // Call: p2.getPrice()
                return calculateDifference(price1, price2);  // Call: calculateDifference()
            }
        });
    }

    /**
     * Anonymous ActionListener (event callback)
     */
    public void setupButtonHandler(Button button) {
        button.addActionListener(new ActionListener() {
            @Override
            public void actionPerformed(ActionEvent e) {
                String command = e.getActionCommand();    // Call: e.getActionCommand()
                processCommand(command);                  // Call: processCommand()
                updateUI();                               // Call: updateUI()
            }
        });
    }

    /**
     * Stream.iterate with lambda
     */
    public List<Integer> generateSequence(int start, int count) {
        return Stream.iterate(start, n -> n < start + count, n -> incrementValue(n))  // Call: incrementValue()
            .collect(Collectors.toList());
    }

    /**
     * Optional.ifPresent with lambda
     */
    public void processOptionalUser(Optional<User> userOpt) {
        userOpt.ifPresent(user -> {
            String name = user.getName();                 // Call: user.getName()
            sendWelcome(name);                            // Call: sendWelcome()
            logAccess(user);                              // Call: logAccess()
        });
    }

    /**
     * CompletableFuture with lambda callbacks
     */
    public CompletableFuture<String> asyncProcessing(int userId) {
        return CompletableFuture.supplyAsync(() -> {
            User user = fetchUser(userId);                // Call: fetchUser()
            return user.getName();                        // Call: user.getName()
        })
        .thenApply(name -> formatName(name))              // Call: formatName()
        .thenAccept(formatted -> saveResult(formatted))   // Call: saveResult()
        .exceptionally(ex -> {
            handleError(ex);                              // Call: handleError()
            return null;
        });
    }

    // Helper methods (stubs)
    private boolean transform(Item item) { return true; }
    private void process(Item item) { }
    private int calculateSum(int a, int b) { return a + b; }
    private Product enrichProduct(Product p) { return p; }
    private void processData() { }
    private void cleanup() { }
    private void logUser(User user) { }
    private String createDTO(String name, String email) { return name; }
    private boolean matchCriteria(User user, Predicate<User> criteria) { return true; }
    private boolean validateUser(User user) { return true; }
    private int compareValues(int a, int b) { return a - b; }
    private Result processData(Data data) { return new Result(); }
    private void enrichResult(Result result) { }
    private int add(int a, int b) { return a + b; }
    private int combine(int a, int b) { return a + b; }
    private int calculateDifference(int a, int b) { return a - b; }
    private void processCommand(String cmd) { }
    private void updateUI() { }
    private int incrementValue(int n) { return n + 1; }
    private void sendWelcome(String name) { }
    private void logAccess(User user) { }
    private User fetchUser(int id) { return new User(); }
    private String formatName(String name) { return name; }
    private void saveResult(String result) { }
    private void handleError(Throwable ex) { }

    // Stub classes
    static class User {
        public boolean isActive() { return true; }
        public String getName() { return ""; }
        public String getEmail() { return ""; }
        public int getAge() { return 0; }
        public boolean isBlocked() { return false; }
        public Optional<Address> getAddress() { return Optional.empty(); }
    }

    static class Item {
        public boolean isValid() { return true; }
        public int getPriority() { return 0; }
    }

    static class Category {
        public List<Product> getProducts() { return new ArrayList<>(); }
    }

    static class Product {
        public boolean inStock() { return true; }
        public int getPriority() { return 0; }
        public String getCategory() { return ""; }
        public String getName() { return ""; }
        public int getPrice() { return 0; }
    }

    static class Order {
        public boolean isValid() { return true; }
        public String getStatus() { return ""; }
        public int getTotal() { return 0; }
        public Date getDate() { return new Date(); }
        public boolean isRecent() { return true; }
    }

    static class Data {
        public boolean isValid() { return true; }
    }

    static class Result { }

    static class Address { }

    static class Button {
        public void addActionListener(ActionListener listener) { }
    }

    interface ActionListener {
        void actionPerformed(ActionEvent e);
    }

    static class ActionEvent {
        public String getActionCommand() { return ""; }
    }
}
