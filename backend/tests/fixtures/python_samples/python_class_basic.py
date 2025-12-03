# python_class_basic.py
# Tests: Class definitions, methods, properties, inheritance
#
# EXPECTED RESULTS:
# Definitions:
#   - Class: Animal (line 24)
#   - Method: Animal.__init__ (line 28)
#   - Method: Animal.speak (line 34)
#   - Method: Animal.name (property getter)
#   - Class: Dog (extends Animal)
#   - Method: Dog.__init__
#   - Method: Dog.speak (override)
#   - Method: Dog.fetch
#   - Class: Cat (extends Animal)
#
# Inheritance:
#   - Dog → Animal
#   - Cat → Animal
#
# Calls:
#   - Dog.__init__ → super().__init__
#   - Dog.speak → Animal.speak (via super)

"""
Class samples for testing OOP patterns.
Tests classes, methods, inheritance, and properties.
"""

from abc import ABC, abstractmethod
from typing import Optional


class Animal:
    """Base class for animals."""
    
    def __init__(self, name: str, age: int = 0):
        """Initialize an animal with name and age."""
        self._name = name
        self._age = age
        self._sound = ""
    
    @property
    def name(self) -> str:
        """Get the animal's name."""
        return self._name
    
    @name.setter
    def name(self, value: str):
        """Set the animal's name."""
        if not value:
            raise ValueError("Name cannot be empty")
        self._name = value
    
    @property
    def age(self) -> int:
        """Get the animal's age."""
        return self._age
    
    def speak(self) -> str:
        """Make the animal speak."""
        return f"{self._name} says: {self._sound}"
    
    def __str__(self) -> str:
        return f"{self.__class__.__name__}(name={self._name}, age={self._age})"
    
    def __repr__(self) -> str:
        return self.__str__()


class Dog(Animal):
    """Dog class - inherits from Animal."""
    
    def __init__(self, name: str, age: int = 0, breed: str = "Unknown"):
        """Initialize a dog with name, age, and breed."""
        super().__init__(name, age)  # Call: Animal.__init__
        self._breed = breed
        self._sound = "Woof!"
    
    @property
    def breed(self) -> str:
        """Get the dog's breed."""
        return self._breed
    
    def speak(self) -> str:
        """Override speak method for dogs."""
        base_message = super().speak()  # Call: Animal.speak
        return f"{base_message} *wag tail*"
    
    def fetch(self, item: str) -> str:
        """Make the dog fetch an item."""
        return f"{self.name} fetches the {item}!"


class Cat(Animal):
    """Cat class - inherits from Animal."""
    
    def __init__(self, name: str, age: int = 0, indoor: bool = True):
        """Initialize a cat."""
        super().__init__(name, age)
        self._indoor = indoor
        self._sound = "Meow!"
    
    @property
    def is_indoor(self) -> bool:
        """Check if the cat is indoor."""
        return self._indoor
    
    def speak(self) -> str:
        """Override speak method for cats."""
        return f"{self.name} says: {self._sound}"
    
    def scratch(self, target: str = "furniture") -> str:
        """Cat scratches something."""
        return f"{self.name} scratches the {target}"


class Shelter:
    """Animal shelter managing multiple animals."""
    
    def __init__(self, name: str):
        """Initialize shelter."""
        self.name = name
        self._animals: list[Animal] = []
    
    def add_animal(self, animal: Animal) -> None:
        """Add an animal to the shelter."""
        self._animals.append(animal)
        print(f"Added {animal.name} to {self.name}")
    
    def remove_animal(self, name: str) -> Optional[Animal]:
        """Remove an animal by name."""
        for i, animal in enumerate(self._animals):
            if animal.name == name:
                return self._animals.pop(i)
        return None
    
    def list_animals(self) -> list[str]:
        """List all animal names."""
        return [animal.name for animal in self._animals]
    
    def make_all_speak(self) -> list[str]:
        """Make all animals speak."""
        return [animal.speak() for animal in self._animals]
