// java_lambda_streams.java
// Tests: Lambda expressions and Stream API call tracking (REQ-16: Callback Body Call Tracking)
//
// EXPECTED RESULTS:
// Definitions:
//   - Class: com.example.streams.OrderProcessor
//   - Method: com.example.streams.OrderProcessor.processOrders
//   - Method: com.example.streams.OrderProcessor.findOrdersByCustomer
//   - Method: com.example.streams.OrderProcessor.calculateTotalRevenue
//   - Method: com.example.streams.OrderProcessor.complexPipeline
//
// Calls INSIDE lambdas (critical for REQ-16):
//   - filter lambda → order.getStatus()
//   - filter lambda → Status.COMPLETED.equals()
//   - map lambda → order.getAmount()
//   - forEach lambda → order.process()
//   - groupingBy lambda → order.getCustomerId()
//
// Stream Pipeline Calls:
//   - processOrders → orders.stream().filter().map().collect()
//   - findOrdersByCustomer → orders.stream().filter().collect()
//   - calculateTotalRevenue → orders.stream().filter().mapToDouble().sum()

package com.example.streams;

import java.util.*;
import java.util.stream.*;

public class OrderProcessor {
    private List<Order> orders = new ArrayList<>();
    
    /**
     * Basic filter-map-collect pipeline with lambdas
     */
    public List<Double> processOrders() {
        // Lambda calls: order.getStatus(), Status.COMPLETED.equals(), order.getAmount()
        List<Double> amounts = orders.stream()
            .filter(order -> Status.COMPLETED.equals(order.getStatus()))
            .map(order -> order.getAmount())
            .collect(Collectors.toList());
        
        return amounts;
    }
    
    /**
     * Filter with complex predicate
     */
    public List<Order> findOrdersByCustomer(String customerId) {
        // Lambda calls: order.getCustomerId(), customerId.equals()
        return orders.stream()
            .filter(order -> {
                String id = order.getCustomerId();
                return customerId.equals(id);
            })
            .collect(Collectors.toList());
    }
    
    /**
     * Reduce operation
     */
    public double calculateTotalRevenue() {
        // Lambda calls inside mapToDouble: order.getAmount()
        return orders.stream()
            .filter(order -> order.getStatus() == Status.COMPLETED)
            .mapToDouble(order -> order.getAmount())
            .sum();
    }
    
    /**
     * Complex multi-step pipeline
     */
    public Map<String, List<Order>> complexPipeline() {
        // Multiple lambdas with calls
        return orders.stream()
            .filter(order -> order.getAmount() > 100.0)  // Call: order.getAmount()
            .filter(order -> {
                Date created = order.getCreatedAt();  // Call: order.getCreatedAt()
                return created != null;
            })
            .sorted((o1, o2) -> {
                // Calls: o1.getAmount(), o2.getAmount(), Double.compare()
                return Double.compare(o1.getAmount(), o2.getAmount());
            })
            .collect(Collectors.groupingBy(
                order -> order.getCustomerId()  // Call: order.getCustomerId()
            ));
    }
    
    /**
     * ForEach with side effects
     */
    public void processAllOrders() {
        // Lambda with method call on each element
        orders.forEach(order -> {
            order.validate();       // Call: order.validate()
            order.process();        // Call: order.process()
            notifyCustomer(order);  // Call: this.notifyCustomer()
        });
    }
    
    /**
     * Optional handling
     */
    public String getFirstOrderId() {
        // Lambda calls inside map and orElseGet
        return orders.stream()
            .findFirst()
            .map(order -> order.getId())  // Call: order.getId()
            .orElseGet(() -> generateDefaultId());  // Call: this.generateDefaultId()
    }
    
    private void notifyCustomer(Order order) {
        System.out.println("Notifying: " + order.getCustomerId());
    }
    
    private String generateDefaultId() {
        return UUID.randomUUID().toString();
    }
}

class Order {
    private String id;
    private String customerId;
    private double amount;
    private Status status;
    private Date createdAt;
    
    public String getId() { return id; }
    public String getCustomerId() { return customerId; }
    public double getAmount() { return amount; }
    public Status getStatus() { return status; }
    public Date getCreatedAt() { return createdAt; }
    
    public void validate() { /* validation logic */ }
    public void process() { /* processing logic */ }
}

enum Status {
    PENDING, PROCESSING, COMPLETED, CANCELLED
}
