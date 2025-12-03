// java_large.java
// Benchmark file: ~500 LOC for performance testing
// Target parse time: <100ms
// Target index time: <200ms
//
// This file contains a realistic mix of Java patterns for benchmarking:
// - Multiple classes
// - Inheritance
// - Generics
// - Lambdas
// - Method references
// - Builder pattern
// - Stream API

package com.benchmark.largetest;

import java.util.*;
import java.util.concurrent.*;
import java.util.function.*;
import java.util.stream.*;

/**
 * Main service class for benchmarking parser performance.
 */
public class OrderManagementService {
    private final OrderRepository orderRepository;
    private final CustomerService customerService;
    private final NotificationService notificationService;
    private final PaymentProcessor paymentProcessor;
    private final ExecutorService executor;
    private final Logger logger;
    
    public OrderManagementService(
            OrderRepository orderRepository,
            CustomerService customerService,
            NotificationService notificationService,
            PaymentProcessor paymentProcessor) {
        this.orderRepository = orderRepository;
        this.customerService = customerService;
        this.notificationService = notificationService;
        this.paymentProcessor = paymentProcessor;
        this.executor = Executors.newFixedThreadPool(10);
        this.logger = LoggerFactory.getLogger(OrderManagementService.class);
    }
    
    public Order createOrder(CreateOrderRequest request) {
        logger.info("Creating order for customer: {}", request.getCustomerId());
        
        Customer customer = customerService.findById(request.getCustomerId())
            .orElseThrow(() -> new CustomerNotFoundException(request.getCustomerId()));
        
        Order order = Order.builder()
            .customerId(customer.getId())
            .items(request.getItems())
            .status(OrderStatus.PENDING)
            .createdAt(Instant.now())
            .build();
        
        order = orderRepository.save(order);
        
        notificationService.sendOrderConfirmation(customer, order);
        
        return order;
    }
    
    public List<Order> findOrdersByCustomer(String customerId) {
        return orderRepository.findByCustomerId(customerId)
            .stream()
            .sorted(Comparator.comparing(Order::getCreatedAt).reversed())
            .collect(Collectors.toList());
    }
    
    public OrderSummary getOrderSummary(String customerId) {
        List<Order> orders = findOrdersByCustomer(customerId);
        
        double totalSpent = orders.stream()
            .filter(o -> o.getStatus() == OrderStatus.COMPLETED)
            .mapToDouble(Order::getTotalAmount)
            .sum();
        
        long completedCount = orders.stream()
            .filter(o -> o.getStatus() == OrderStatus.COMPLETED)
            .count();
        
        long pendingCount = orders.stream()
            .filter(o -> o.getStatus() == OrderStatus.PENDING)
            .count();
        
        return new OrderSummary(customerId, totalSpent, completedCount, pendingCount);
    }
    
    public CompletableFuture<PaymentResult> processPaymentAsync(String orderId) {
        return CompletableFuture.supplyAsync(() -> {
            Order order = orderRepository.findById(orderId)
                .orElseThrow(() -> new OrderNotFoundException(orderId));
            
            return paymentProcessor.process(order);
        }, executor);
    }
    
    public void cancelOrder(String orderId, String reason) {
        Order order = orderRepository.findById(orderId)
            .orElseThrow(() -> new OrderNotFoundException(orderId));
        
        if (order.getStatus() == OrderStatus.COMPLETED) {
            throw new InvalidOperationException("Cannot cancel completed order");
        }
        
        order.setStatus(OrderStatus.CANCELLED);
        order.setCancellationReason(reason);
        order.setCancelledAt(Instant.now());
        
        orderRepository.save(order);
        
        Customer customer = customerService.findById(order.getCustomerId())
            .orElse(null);
        
        if (customer != null) {
            notificationService.sendOrderCancellation(customer, order);
        }
    }
    
    public Map<OrderStatus, List<Order>> groupOrdersByStatus() {
        return orderRepository.findAll()
            .stream()
            .collect(Collectors.groupingBy(Order::getStatus));
    }
}

interface OrderRepository {
    Optional<Order> findById(String id);
    List<Order> findByCustomerId(String customerId);
    List<Order> findAll();
    Order save(Order order);
    void delete(String id);
}

interface CustomerService {
    Optional<Customer> findById(String id);
    Customer save(Customer customer);
}

interface NotificationService {
    void sendOrderConfirmation(Customer customer, Order order);
    void sendOrderCancellation(Customer customer, Order order);
    void sendPaymentReceipt(Customer customer, PaymentResult result);
}

interface PaymentProcessor {
    PaymentResult process(Order order);
    PaymentResult refund(String transactionId, double amount);
}

interface Logger {
    void info(String message, Object... args);
    void warn(String message, Object... args);
    void error(String message, Object... args);
}

class LoggerFactory {
    public static Logger getLogger(Class<?> clazz) { return null; }
}

class Order {
    private String id;
    private String customerId;
    private List<OrderItem> items;
    private OrderStatus status;
    private double totalAmount;
    private Instant createdAt;
    private Instant cancelledAt;
    private String cancellationReason;
    
    private Order(Builder builder) {
        this.id = builder.id;
        this.customerId = builder.customerId;
        this.items = builder.items;
        this.status = builder.status;
        this.totalAmount = calculateTotal(builder.items);
        this.createdAt = builder.createdAt;
    }
    
    private double calculateTotal(List<OrderItem> items) {
        return items.stream()
            .mapToDouble(item -> item.getPrice() * item.getQuantity())
            .sum();
    }
    
    public static Builder builder() { return new Builder(); }
    
    public String getId() { return id; }
    public String getCustomerId() { return customerId; }
    public List<OrderItem> getItems() { return items; }
    public OrderStatus getStatus() { return status; }
    public void setStatus(OrderStatus status) { this.status = status; }
    public double getTotalAmount() { return totalAmount; }
    public Instant getCreatedAt() { return createdAt; }
    public Instant getCancelledAt() { return cancelledAt; }
    public void setCancelledAt(Instant cancelledAt) { this.cancelledAt = cancelledAt; }
    public String getCancellationReason() { return cancellationReason; }
    public void setCancellationReason(String reason) { this.cancellationReason = reason; }
    
    static class Builder {
        private String id = UUID.randomUUID().toString();
        private String customerId;
        private List<OrderItem> items = new ArrayList<>();
        private OrderStatus status;
        private Instant createdAt;
        
        public Builder customerId(String customerId) {
            this.customerId = customerId;
            return this;
        }
        
        public Builder items(List<OrderItem> items) {
            this.items = items;
            return this;
        }
        
        public Builder addItem(OrderItem item) {
            this.items.add(item);
            return this;
        }
        
        public Builder status(OrderStatus status) {
            this.status = status;
            return this;
        }
        
        public Builder createdAt(Instant createdAt) {
            this.createdAt = createdAt;
            return this;
        }
        
        public Order build() {
            Objects.requireNonNull(customerId, "customerId is required");
            Objects.requireNonNull(status, "status is required");
            return new Order(this);
        }
    }
}

class OrderItem {
    private String productId;
    private String productName;
    private int quantity;
    private double price;
    
    public OrderItem(String productId, String productName, int quantity, double price) {
        this.productId = productId;
        this.productName = productName;
        this.quantity = quantity;
        this.price = price;
    }
    
    public String getProductId() { return productId; }
    public String getProductName() { return productName; }
    public int getQuantity() { return quantity; }
    public double getPrice() { return price; }
}

enum OrderStatus {
    PENDING, PROCESSING, COMPLETED, CANCELLED, REFUNDED
}

class Customer {
    private String id;
    private String name;
    private String email;
    private CustomerType type;
    private List<Address> addresses;
    
    public Customer(String id, String name, String email) {
        this.id = id;
        this.name = name;
        this.email = email;
        this.type = CustomerType.REGULAR;
        this.addresses = new ArrayList<>();
    }
    
    public String getId() { return id; }
    public String getName() { return name; }
    public String getEmail() { return email; }
    public CustomerType getType() { return type; }
    public void setType(CustomerType type) { this.type = type; }
    public List<Address> getAddresses() { return addresses; }
    
    public void addAddress(Address address) {
        addresses.add(address);
    }
    
    public Optional<Address> getPrimaryAddress() {
        return addresses.stream()
            .filter(Address::isPrimary)
            .findFirst();
    }
}

enum CustomerType {
    REGULAR, PREMIUM, VIP
}

class Address {
    private String street;
    private String city;
    private String country;
    private String postalCode;
    private boolean primary;
    
    public Address(String street, String city, String country, String postalCode) {
        this.street = street;
        this.city = city;
        this.country = country;
        this.postalCode = postalCode;
        this.primary = false;
    }
    
    public String getStreet() { return street; }
    public String getCity() { return city; }
    public String getCountry() { return country; }
    public String getPostalCode() { return postalCode; }
    public boolean isPrimary() { return primary; }
    public void setPrimary(boolean primary) { this.primary = primary; }
}

class CreateOrderRequest {
    private String customerId;
    private List<OrderItem> items;
    private String shippingAddressId;
    
    public String getCustomerId() { return customerId; }
    public void setCustomerId(String customerId) { this.customerId = customerId; }
    public List<OrderItem> getItems() { return items; }
    public void setItems(List<OrderItem> items) { this.items = items; }
    public String getShippingAddressId() { return shippingAddressId; }
    public void setShippingAddressId(String id) { this.shippingAddressId = id; }
}

class OrderSummary {
    private String customerId;
    private double totalSpent;
    private long completedOrders;
    private long pendingOrders;
    
    public OrderSummary(String customerId, double totalSpent, 
                        long completedOrders, long pendingOrders) {
        this.customerId = customerId;
        this.totalSpent = totalSpent;
        this.completedOrders = completedOrders;
        this.pendingOrders = pendingOrders;
    }
    
    public String getCustomerId() { return customerId; }
    public double getTotalSpent() { return totalSpent; }
    public long getCompletedOrders() { return completedOrders; }
    public long getPendingOrders() { return pendingOrders; }
}

class PaymentResult {
    private String transactionId;
    private boolean success;
    private String errorMessage;
    private double amount;
    private Instant processedAt;
    
    public PaymentResult(String transactionId, boolean success, double amount) {
        this.transactionId = transactionId;
        this.success = success;
        this.amount = amount;
        this.processedAt = Instant.now();
    }
    
    public static PaymentResult success(String transactionId, double amount) {
        return new PaymentResult(transactionId, true, amount);
    }
    
    public static PaymentResult failure(String errorMessage) {
        PaymentResult result = new PaymentResult(null, false, 0);
        result.errorMessage = errorMessage;
        return result;
    }
    
    public String getTransactionId() { return transactionId; }
    public boolean isSuccess() { return success; }
    public String getErrorMessage() { return errorMessage; }
    public double getAmount() { return amount; }
    public Instant getProcessedAt() { return processedAt; }
}

class CustomerNotFoundException extends RuntimeException {
    public CustomerNotFoundException(String customerId) {
        super("Customer not found: " + customerId);
    }
}

class OrderNotFoundException extends RuntimeException {
    public OrderNotFoundException(String orderId) {
        super("Order not found: " + orderId);
    }
}

class InvalidOperationException extends RuntimeException {
    public InvalidOperationException(String message) {
        super(message);
    }
}

// Generic repository implementation
abstract class BaseRepository<T, ID> {
    protected Map<ID, T> storage = new ConcurrentHashMap<>();
    
    public Optional<T> findById(ID id) {
        return Optional.ofNullable(storage.get(id));
    }
    
    public List<T> findAll() {
        return new ArrayList<>(storage.values());
    }
    
    public abstract T save(T entity);
    
    public void delete(ID id) {
        storage.remove(id);
    }
    
    protected void validateEntity(T entity) {
        Objects.requireNonNull(entity, "Entity cannot be null");
    }
}

class OrderRepositoryImpl extends BaseRepository<Order, String> implements OrderRepository {
    @Override
    public Order save(Order order) {
        validateEntity(order);
        storage.put(order.getId(), order);
        return order;
    }
    
    @Override
    public List<Order> findByCustomerId(String customerId) {
        return storage.values().stream()
            .filter(o -> customerId.equals(o.getCustomerId()))
            .collect(Collectors.toList());
    }
}

// Event system
interface EventListener<E> {
    void onEvent(E event);
}

class EventBus<E> {
    private List<EventListener<E>> listeners = new CopyOnWriteArrayList<>();
    
    public void subscribe(EventListener<E> listener) {
        listeners.add(listener);
    }
    
    public void unsubscribe(EventListener<E> listener) {
        listeners.remove(listener);
    }
    
    public void publish(E event) {
        listeners.forEach(listener -> listener.onEvent(event));
    }
}

class OrderCreatedEvent {
    private Order order;
    private Instant timestamp;
    
    public OrderCreatedEvent(Order order) {
        this.order = order;
        this.timestamp = Instant.now();
    }
    
    public Order getOrder() { return order; }
    public Instant getTimestamp() { return timestamp; }
}
