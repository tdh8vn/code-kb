# python_large.py
# Benchmark file: ~500 LOC for performance testing
# Target parse time: <80ms
# Target index time: <150ms
#
# This file contains a realistic mix of Python patterns for benchmarking:
# - Multiple classes with inheritance
# - Type hints and generics
# - Decorators
# - Async/await
# - Context managers
# - Dataclasses

"""
Large Python file for benchmarking parser performance.
Contains realistic patterns: services, repositories, models, and utilities.
"""

from __future__ import annotations

import asyncio
import logging
from abc import ABC, abstractmethod
from contextlib import asynccontextmanager
from dataclasses import dataclass, field
from datetime import datetime, timedelta
from enum import Enum, auto
from functools import wraps
from typing import (
    Any, Callable, Dict, Generic, List, Optional, 
    Protocol, Tuple, TypeVar, Union
)
from uuid import UUID, uuid4

# Type variables
T = TypeVar('T')
ID = TypeVar('ID')
EntityT = TypeVar('EntityT', bound='Entity')

# Configure logging
logger = logging.getLogger(__name__)


class OrderStatus(Enum):
    """Order status enumeration."""
    PENDING = auto()
    PROCESSING = auto()
    COMPLETED = auto()
    CANCELLED = auto()
    REFUNDED = auto()


class CustomerType(Enum):
    """Customer type enumeration."""
    REGULAR = "regular"
    PREMIUM = "premium"
    VIP = "vip"


@dataclass
class Entity:
    """Base entity with common fields."""
    id: UUID = field(default_factory=uuid4)
    created_at: datetime = field(default_factory=datetime.utcnow)
    updated_at: Optional[datetime] = None


@dataclass
class Customer(Entity):
    """Customer entity."""
    name: str = ""
    email: str = ""
    customer_type: CustomerType = CustomerType.REGULAR
    addresses: List[Address] = field(default_factory=list)
    
    def add_address(self, address: Address) -> None:
        """Add address to customer."""
        self.addresses.append(address)
    
    def get_primary_address(self) -> Optional[Address]:
        """Get primary address if exists."""
        for addr in self.addresses:
            if addr.is_primary:
                return addr
        return None
    
    def upgrade_to_premium(self) -> None:
        """Upgrade customer to premium."""
        if self.customer_type == CustomerType.REGULAR:
            self.customer_type = CustomerType.PREMIUM
            self.updated_at = datetime.utcnow()


@dataclass
class Address:
    """Address value object."""
    street: str
    city: str
    country: str
    postal_code: str
    is_primary: bool = False


@dataclass
class OrderItem:
    """Order item value object."""
    product_id: UUID
    product_name: str
    quantity: int
    price: float
    
    @property
    def subtotal(self) -> float:
        """Calculate item subtotal."""
        return self.quantity * self.price


@dataclass
class Order(Entity):
    """Order entity."""
    customer_id: UUID = field(default_factory=uuid4)
    items: List[OrderItem] = field(default_factory=list)
    status: OrderStatus = OrderStatus.PENDING
    cancelled_at: Optional[datetime] = None
    cancellation_reason: Optional[str] = None
    
    @property
    def total_amount(self) -> float:
        """Calculate total order amount."""
        return sum(item.subtotal for item in self.items)
    
    def add_item(self, item: OrderItem) -> None:
        """Add item to order."""
        self.items.append(item)
        self.updated_at = datetime.utcnow()
    
    def cancel(self, reason: str) -> None:
        """Cancel the order."""
        if self.status == OrderStatus.COMPLETED:
            raise InvalidOperationError("Cannot cancel completed order")
        self.status = OrderStatus.CANCELLED
        self.cancellation_reason = reason
        self.cancelled_at = datetime.utcnow()
        self.updated_at = datetime.utcnow()


@dataclass
class PaymentResult:
    """Payment processing result."""
    transaction_id: Optional[str]
    success: bool
    amount: float
    error_message: Optional[str] = None
    processed_at: datetime = field(default_factory=datetime.utcnow)
    
    @classmethod
    def success(cls, transaction_id: str, amount: float) -> PaymentResult:
        """Create successful payment result."""
        return cls(transaction_id=transaction_id, success=True, amount=amount)
    
    @classmethod
    def failure(cls, error_message: str) -> PaymentResult:
        """Create failed payment result."""
        return cls(transaction_id=None, success=False, amount=0, error_message=error_message)


# Exceptions
class DomainException(Exception):
    """Base domain exception."""
    pass


class EntityNotFoundError(DomainException):
    """Entity not found exception."""
    def __init__(self, entity_type: str, entity_id: UUID):
        super().__init__(f"{entity_type} not found: {entity_id}")
        self.entity_type = entity_type
        self.entity_id = entity_id


class InvalidOperationError(DomainException):
    """Invalid operation exception."""
    pass


# Repository protocol
class Repository(Protocol[EntityT, ID]):
    """Generic repository protocol."""
    
    async def find_by_id(self, id: ID) -> Optional[EntityT]:
        """Find entity by ID."""
        ...
    
    async def find_all(self) -> List[EntityT]:
        """Find all entities."""
        ...
    
    async def save(self, entity: EntityT) -> EntityT:
        """Save entity."""
        ...
    
    async def delete(self, id: ID) -> bool:
        """Delete entity by ID."""
        ...


class InMemoryRepository(Generic[EntityT]):
    """In-memory repository implementation."""
    
    def __init__(self):
        self._storage: Dict[UUID, EntityT] = {}
    
    async def find_by_id(self, id: UUID) -> Optional[EntityT]:
        """Find entity by ID."""
        return self._storage.get(id)
    
    async def find_all(self) -> List[EntityT]:
        """Find all entities."""
        return list(self._storage.values())
    
    async def save(self, entity: EntityT) -> EntityT:
        """Save entity."""
        self._storage[entity.id] = entity
        return entity
    
    async def delete(self, id: UUID) -> bool:
        """Delete entity by ID."""
        if id in self._storage:
            del self._storage[id]
            return True
        return False


class OrderRepository(InMemoryRepository[Order]):
    """Order-specific repository."""
    
    async def find_by_customer_id(self, customer_id: UUID) -> List[Order]:
        """Find orders by customer ID."""
        return [
            order for order in self._storage.values()
            if order.customer_id == customer_id
        ]
    
    async def find_by_status(self, status: OrderStatus) -> List[Order]:
        """Find orders by status."""
        return [
            order for order in self._storage.values()
            if order.status == status
        ]


# Decorators
def log_execution(func: Callable) -> Callable:
    """Decorator to log function execution."""
    @wraps(func)
    async def wrapper(*args, **kwargs):
        logger.info(f"Executing {func.__name__}")
        start = datetime.utcnow()
        try:
            result = await func(*args, **kwargs)
            duration = datetime.utcnow() - start
            logger.info(f"{func.__name__} completed in {duration}")
            return result
        except Exception as e:
            logger.error(f"{func.__name__} failed: {e}")
            raise
    return wrapper


def retry(max_attempts: int = 3, delay: float = 1.0):
    """Decorator for retry logic."""
    def decorator(func: Callable) -> Callable:
        @wraps(func)
        async def wrapper(*args, **kwargs):
            last_exception = None
            for attempt in range(max_attempts):
                try:
                    return await func(*args, **kwargs)
                except Exception as e:
                    last_exception = e
                    logger.warning(f"Attempt {attempt + 1} failed: {e}")
                    if attempt < max_attempts - 1:
                        await asyncio.sleep(delay)
            raise last_exception
        return wrapper
    return decorator


# Services
class NotificationService(ABC):
    """Abstract notification service."""
    
    @abstractmethod
    async def send_order_confirmation(self, customer: Customer, order: Order) -> None:
        """Send order confirmation."""
        pass
    
    @abstractmethod
    async def send_order_cancellation(self, customer: Customer, order: Order) -> None:
        """Send order cancellation."""
        pass


class EmailNotificationService(NotificationService):
    """Email notification service implementation."""
    
    def __init__(self, smtp_host: str, smtp_port: int):
        self.smtp_host = smtp_host
        self.smtp_port = smtp_port
    
    async def send_order_confirmation(self, customer: Customer, order: Order) -> None:
        """Send order confirmation email."""
        logger.info(f"Sending confirmation to {customer.email} for order {order.id}")
        # Simulate sending email
        await asyncio.sleep(0.1)
    
    async def send_order_cancellation(self, customer: Customer, order: Order) -> None:
        """Send order cancellation email."""
        logger.info(f"Sending cancellation to {customer.email} for order {order.id}")
        await asyncio.sleep(0.1)


class PaymentProcessor(ABC):
    """Abstract payment processor."""
    
    @abstractmethod
    async def process(self, order: Order) -> PaymentResult:
        """Process payment."""
        pass
    
    @abstractmethod
    async def refund(self, transaction_id: str, amount: float) -> PaymentResult:
        """Process refund."""
        pass


class StripePaymentProcessor(PaymentProcessor):
    """Stripe payment processor implementation."""
    
    def __init__(self, api_key: str):
        self.api_key = api_key
    
    @retry(max_attempts=3, delay=0.5)
    async def process(self, order: Order) -> PaymentResult:
        """Process payment via Stripe."""
        logger.info(f"Processing payment for order {order.id}")
        await asyncio.sleep(0.2)  # Simulate API call
        transaction_id = f"txn_{uuid4().hex[:16]}"
        return PaymentResult.success(transaction_id, order.total_amount)
    
    async def refund(self, transaction_id: str, amount: float) -> PaymentResult:
        """Process refund via Stripe."""
        logger.info(f"Processing refund for {transaction_id}")
        await asyncio.sleep(0.2)
        refund_id = f"ref_{uuid4().hex[:16]}"
        return PaymentResult.success(refund_id, amount)


class OrderService:
    """Order management service."""
    
    def __init__(
        self,
        order_repository: OrderRepository,
        customer_repository: InMemoryRepository[Customer],
        notification_service: NotificationService,
        payment_processor: PaymentProcessor
    ):
        self.order_repo = order_repository
        self.customer_repo = customer_repository
        self.notifications = notification_service
        self.payments = payment_processor
    
    @log_execution
    async def create_order(self, customer_id: UUID, items: List[OrderItem]) -> Order:
        """Create a new order."""
        customer = await self.customer_repo.find_by_id(customer_id)
        if not customer:
            raise EntityNotFoundError("Customer", customer_id)
        
        order = Order(customer_id=customer_id, items=items)
        order = await self.order_repo.save(order)
        
        await self.notifications.send_order_confirmation(customer, order)
        
        return order
    
    @log_execution
    async def cancel_order(self, order_id: UUID, reason: str) -> Order:
        """Cancel an order."""
        order = await self.order_repo.find_by_id(order_id)
        if not order:
            raise EntityNotFoundError("Order", order_id)
        
        order.cancel(reason)
        order = await self.order_repo.save(order)
        
        customer = await self.customer_repo.find_by_id(order.customer_id)
        if customer:
            await self.notifications.send_order_cancellation(customer, order)
        
        return order
    
    @log_execution
    async def process_payment(self, order_id: UUID) -> PaymentResult:
        """Process payment for order."""
        order = await self.order_repo.find_by_id(order_id)
        if not order:
            raise EntityNotFoundError("Order", order_id)
        
        result = await self.payments.process(order)
        
        if result.success:
            order.status = OrderStatus.COMPLETED
            await self.order_repo.save(order)
        
        return result
    
    async def get_customer_orders(self, customer_id: UUID) -> List[Order]:
        """Get all orders for a customer."""
        return await self.order_repo.find_by_customer_id(customer_id)
    
    async def get_order_summary(self, customer_id: UUID) -> Dict[str, Any]:
        """Get order summary for customer."""
        orders = await self.get_customer_orders(customer_id)
        
        completed = [o for o in orders if o.status == OrderStatus.COMPLETED]
        pending = [o for o in orders if o.status == OrderStatus.PENDING]
        
        return {
            "customer_id": str(customer_id),
            "total_orders": len(orders),
            "completed_orders": len(completed),
            "pending_orders": len(pending),
            "total_spent": sum(o.total_amount for o in completed)
        }


# Context managers
@asynccontextmanager
async def transaction():
    """Async context manager for transactions."""
    logger.info("Beginning transaction")
    try:
        yield
        logger.info("Committing transaction")
    except Exception as e:
        logger.error(f"Rolling back transaction: {e}")
        raise


# Event system
@dataclass
class Event:
    """Base event class."""
    timestamp: datetime = field(default_factory=datetime.utcnow)


@dataclass
class OrderCreatedEvent(Event):
    """Order created event."""
    order: Order = None


@dataclass  
class OrderCancelledEvent(Event):
    """Order cancelled event."""
    order: Order = None
    reason: str = ""


class EventBus:
    """Simple event bus implementation."""
    
    def __init__(self):
        self._handlers: Dict[type, List[Callable]] = {}
    
    def subscribe(self, event_type: type, handler: Callable) -> None:
        """Subscribe to event type."""
        if event_type not in self._handlers:
            self._handlers[event_type] = []
        self._handlers[event_type].append(handler)
    
    async def publish(self, event: Event) -> None:
        """Publish event to subscribers."""
        handlers = self._handlers.get(type(event), [])
        for handler in handlers:
            await handler(event)


# Utility functions
def calculate_discount(customer: Customer, amount: float) -> float:
    """Calculate discount based on customer type."""
    discounts = {
        CustomerType.REGULAR: 0.0,
        CustomerType.PREMIUM: 0.1,
        CustomerType.VIP: 0.2
    }
    discount_rate = discounts.get(customer.customer_type, 0.0)
    return amount * discount_rate


def format_currency(amount: float, currency: str = "USD") -> str:
    """Format amount as currency string."""
    symbols = {"USD": "$", "EUR": "€", "GBP": "£"}
    symbol = symbols.get(currency, currency)
    return f"{symbol}{amount:,.2f}"
