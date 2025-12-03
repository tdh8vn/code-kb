// js_large.js
// Benchmark file: ~500 LOC for performance testing
// Target parse time: <70ms
// Target index time: <130ms
//
// This file contains a realistic mix of JavaScript/Node.js patterns:
// - ES6 classes
// - Async/await
// - Event emitters
// - Streams
// - Error handling
// - Module patterns

/**
 * Large JavaScript file for benchmarking parser performance.
 * Contains realistic Node.js patterns: services, repositories, models.
 */

const { EventEmitter } = require('events');
const crypto = require('crypto');

// Enums as frozen objects
const OrderStatus = Object.freeze({
    PENDING: 'pending',
    PROCESSING: 'processing',
    COMPLETED: 'completed',
    CANCELLED: 'cancelled',
    REFUNDED: 'refunded'
});

const CustomerType = Object.freeze({
    REGULAR: 'regular',
    PREMIUM: 'premium',
    VIP: 'vip'
});

// Utility functions
function generateId() {
    return crypto.randomUUID();
}

function formatCurrency(amount, currency = 'USD') {
    const symbols = { USD: '$', EUR: '€', GBP: '£' };
    const symbol = symbols[currency] || currency;
    return `${symbol}${amount.toFixed(2)}`;
}

function sleep(ms) {
    return new Promise(resolve => setTimeout(resolve, ms));
}

// Base Entity class
class Entity {
    constructor() {
        this.id = generateId();
        this.createdAt = new Date();
        this.updatedAt = null;
    }
    
    markUpdated() {
        this.updatedAt = new Date();
    }
}

// Customer model
class Customer extends Entity {
    constructor(name, email) {
        super();
        this.name = name;
        this.email = email;
        this.type = CustomerType.REGULAR;
        this.addresses = [];
    }
    
    addAddress(address) {
        this.addresses.push(address);
        this.markUpdated();
    }
    
    getPrimaryAddress() {
        return this.addresses.find(addr => addr.isPrimary) || null;
    }
    
    upgradeToPremium() {
        if (this.type === CustomerType.REGULAR) {
            this.type = CustomerType.PREMIUM;
            this.markUpdated();
        }
    }
    
    upgradeToVIP() {
        this.type = CustomerType.VIP;
        this.markUpdated();
    }
}

// Address value object
class Address {
    constructor(street, city, country, postalCode) {
        this.street = street;
        this.city = city;
        this.country = country;
        this.postalCode = postalCode;
        this.isPrimary = false;
    }
    
    setAsPrimary() {
        this.isPrimary = true;
    }
}

// Order Item
class OrderItem {
    constructor(productId, productName, quantity, price) {
        this.productId = productId;
        this.productName = productName;
        this.quantity = quantity;
        this.price = price;
    }
    
    get subtotal() {
        return this.quantity * this.price;
    }
}

// Order model
class Order extends Entity {
    constructor(customerId) {
        super();
        this.customerId = customerId;
        this.items = [];
        this.status = OrderStatus.PENDING;
        this.cancelledAt = null;
        this.cancellationReason = null;
    }
    
    get totalAmount() {
        return this.items.reduce((sum, item) => sum + item.subtotal, 0);
    }
    
    addItem(item) {
        this.items.push(item);
        this.markUpdated();
    }
    
    cancel(reason) {
        if (this.status === OrderStatus.COMPLETED) {
            throw new InvalidOperationError('Cannot cancel completed order');
        }
        this.status = OrderStatus.CANCELLED;
        this.cancellationReason = reason;
        this.cancelledAt = new Date();
        this.markUpdated();
    }
    
    complete() {
        this.status = OrderStatus.COMPLETED;
        this.markUpdated();
    }
}

// Payment Result
class PaymentResult {
    constructor(transactionId, success, amount, errorMessage = null) {
        this.transactionId = transactionId;
        this.success = success;
        this.amount = amount;
        this.errorMessage = errorMessage;
        this.processedAt = new Date();
    }
    
    static success(transactionId, amount) {
        return new PaymentResult(transactionId, true, amount);
    }
    
    static failure(errorMessage) {
        return new PaymentResult(null, false, 0, errorMessage);
    }
}

// Custom Errors
class DomainError extends Error {
    constructor(message) {
        super(message);
        this.name = this.constructor.name;
    }
}

class EntityNotFoundError extends DomainError {
    constructor(entityType, entityId) {
        super(`${entityType} not found: ${entityId}`);
        this.entityType = entityType;
        this.entityId = entityId;
    }
}

class InvalidOperationError extends DomainError {
    constructor(message) {
        super(message);
    }
}

// Generic Repository
class InMemoryRepository {
    constructor() {
        this.storage = new Map();
    }
    
    async findById(id) {
        return this.storage.get(id) || null;
    }
    
    async findAll() {
        return Array.from(this.storage.values());
    }
    
    async save(entity) {
        this.storage.set(entity.id, entity);
        return entity;
    }
    
    async delete(id) {
        return this.storage.delete(id);
    }
    
    async count() {
        return this.storage.size;
    }
}

// Order Repository
class OrderRepository extends InMemoryRepository {
    async findByCustomerId(customerId) {
        const orders = await this.findAll();
        return orders.filter(order => order.customerId === customerId);
    }
    
    async findByStatus(status) {
        const orders = await this.findAll();
        return orders.filter(order => order.status === status);
    }
    
    async findPending() {
        return this.findByStatus(OrderStatus.PENDING);
    }
    
    async findCompleted() {
        return this.findByStatus(OrderStatus.COMPLETED);
    }
}

// Customer Repository
class CustomerRepository extends InMemoryRepository {
    async findByEmail(email) {
        const customers = await this.findAll();
        return customers.find(c => c.email === email) || null;
    }
    
    async findByType(type) {
        const customers = await this.findAll();
        return customers.filter(c => c.type === type);
    }
}

// Notification Service
class NotificationService {
    constructor(config = {}) {
        this.config = config;
        this.sentNotifications = [];
    }
    
    async sendOrderConfirmation(customer, order) {
        console.log(`Sending order confirmation to ${customer.email}`);
        await sleep(100);
        this.sentNotifications.push({
            type: 'order_confirmation',
            customerId: customer.id,
            orderId: order.id,
            sentAt: new Date()
        });
    }
    
    async sendOrderCancellation(customer, order) {
        console.log(`Sending cancellation notice to ${customer.email}`);
        await sleep(100);
        this.sentNotifications.push({
            type: 'order_cancellation',
            customerId: customer.id,
            orderId: order.id,
            sentAt: new Date()
        });
    }
    
    async sendPaymentReceipt(customer, paymentResult) {
        console.log(`Sending payment receipt to ${customer.email}`);
        await sleep(100);
        this.sentNotifications.push({
            type: 'payment_receipt',
            customerId: customer.id,
            transactionId: paymentResult.transactionId,
            sentAt: new Date()
        });
    }
}

// Payment Processor
class PaymentProcessor {
    constructor(apiKey) {
        this.apiKey = apiKey;
        this.processedPayments = [];
    }
    
    async process(order) {
        console.log(`Processing payment for order ${order.id}`);
        await sleep(200);
        
        const transactionId = `txn_${generateId().substring(0, 16)}`;
        const result = PaymentResult.success(transactionId, order.totalAmount);
        
        this.processedPayments.push({
            orderId: order.id,
            result,
            processedAt: new Date()
        });
        
        return result;
    }
    
    async refund(transactionId, amount) {
        console.log(`Processing refund for ${transactionId}`);
        await sleep(200);
        
        const refundId = `ref_${generateId().substring(0, 16)}`;
        return PaymentResult.success(refundId, amount);
    }
}

// Event Bus
class EventBus extends EventEmitter {
    constructor() {
        super();
        this.eventHistory = [];
    }
    
    publish(eventName, data) {
        const event = {
            name: eventName,
            data,
            timestamp: new Date()
        };
        this.eventHistory.push(event);
        this.emit(eventName, event);
    }
    
    subscribe(eventName, handler) {
        this.on(eventName, handler);
    }
    
    unsubscribe(eventName, handler) {
        this.off(eventName, handler);
    }
}

// Order Service
class OrderService {
    constructor(orderRepo, customerRepo, notificationService, paymentProcessor, eventBus) {
        this.orderRepo = orderRepo;
        this.customerRepo = customerRepo;
        this.notifications = notificationService;
        this.payments = paymentProcessor;
        this.eventBus = eventBus;
    }
    
    async createOrder(customerId, items) {
        const customer = await this.customerRepo.findById(customerId);
        if (!customer) {
            throw new EntityNotFoundError('Customer', customerId);
        }
        
        const order = new Order(customerId);
        items.forEach(item => order.addItem(item));
        
        await this.orderRepo.save(order);
        await this.notifications.sendOrderConfirmation(customer, order);
        
        this.eventBus.publish('order.created', { order, customer });
        
        return order;
    }
    
    async cancelOrder(orderId, reason) {
        const order = await this.orderRepo.findById(orderId);
        if (!order) {
            throw new EntityNotFoundError('Order', orderId);
        }
        
        order.cancel(reason);
        await this.orderRepo.save(order);
        
        const customer = await this.customerRepo.findById(order.customerId);
        if (customer) {
            await this.notifications.sendOrderCancellation(customer, order);
        }
        
        this.eventBus.publish('order.cancelled', { order, reason });
        
        return order;
    }
    
    async processPayment(orderId) {
        const order = await this.orderRepo.findById(orderId);
        if (!order) {
            throw new EntityNotFoundError('Order', orderId);
        }
        
        const result = await this.payments.process(order);
        
        if (result.success) {
            order.complete();
            await this.orderRepo.save(order);
            
            const customer = await this.customerRepo.findById(order.customerId);
            if (customer) {
                await this.notifications.sendPaymentReceipt(customer, result);
            }
            
            this.eventBus.publish('payment.completed', { order, result });
        } else {
            this.eventBus.publish('payment.failed', { order, result });
        }
        
        return result;
    }
    
    async getCustomerOrders(customerId) {
        const orders = await this.orderRepo.findByCustomerId(customerId);
        return orders.sort((a, b) => b.createdAt - a.createdAt);
    }
    
    async getOrderSummary(customerId) {
        const orders = await this.getCustomerOrders(customerId);
        
        const completed = orders.filter(o => o.status === OrderStatus.COMPLETED);
        const pending = orders.filter(o => o.status === OrderStatus.PENDING);
        
        return {
            customerId,
            totalOrders: orders.length,
            completedOrders: completed.length,
            pendingOrders: pending.length,
            totalSpent: completed.reduce((sum, o) => sum + o.totalAmount, 0)
        };
    }
}

// Discount Calculator
function calculateDiscount(customer, amount) {
    const discountRates = {
        [CustomerType.REGULAR]: 0,
        [CustomerType.PREMIUM]: 0.1,
        [CustomerType.VIP]: 0.2
    };
    const rate = discountRates[customer.type] || 0;
    return amount * rate;
}

// Factory function
function createOrderService(config = {}) {
    const orderRepo = new OrderRepository();
    const customerRepo = new CustomerRepository();
    const notifications = new NotificationService(config.notifications);
    const payments = new PaymentProcessor(config.paymentApiKey);
    const eventBus = new EventBus();
    
    return new OrderService(
        orderRepo,
        customerRepo,
        notifications,
        payments,
        eventBus
    );
}

// Exports
module.exports = {
    // Enums
    OrderStatus,
    CustomerType,
    
    // Models
    Entity,
    Customer,
    Address,
    Order,
    OrderItem,
    PaymentResult,
    
    // Errors
    DomainError,
    EntityNotFoundError,
    InvalidOperationError,
    
    // Repositories
    InMemoryRepository,
    OrderRepository,
    CustomerRepository,
    
    // Services
    NotificationService,
    PaymentProcessor,
    OrderService,
    EventBus,
    
    // Utilities
    generateId,
    formatCurrency,
    calculateDiscount,
    createOrderService
};
