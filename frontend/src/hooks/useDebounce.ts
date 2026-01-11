// Custom debounce hook for performance optimization

import { useState, useEffect, useCallback, useRef } from 'react'

/**
 * Debounces a value - returns the value after the specified delay
 */
export function useDebounce<T>(value: T, delay: number): T {
  const [debouncedValue, setDebouncedValue] = useState<T>(value)

  useEffect(() => {
    const timer = setTimeout(() => {
      setDebouncedValue(value)
    }, delay)

    return () => {
      clearTimeout(timer)
    }
  }, [value, delay])

  return debouncedValue
}

/**
 * Creates a debounced callback function
 * The callback will only execute after the specified delay since the last call
 */
export function useDebouncedCallback<T extends (...args: Parameters<T>) => void>(
  callback: T,
  delay: number
): (...args: Parameters<T>) => void {
  const timeoutRef = useRef<ReturnType<typeof setTimeout> | null>(null)
  const callbackRef = useRef(callback)

  // Keep callback ref up to date
  useEffect(() => {
    callbackRef.current = callback
  }, [callback])

  // Cleanup on unmount
  useEffect(() => {
    return () => {
      if (timeoutRef.current) {
        clearTimeout(timeoutRef.current)
      }
    }
  }, [])

  return useCallback((...args: Parameters<T>) => {
    if (timeoutRef.current) {
      clearTimeout(timeoutRef.current)
    }

    timeoutRef.current = setTimeout(() => {
      callbackRef.current(...args)
    }, delay)
  }, [delay])
}

/**
 * Creates a debounced hover handler that clears immediately on mouse leave
 * Useful for UI highlighting where enter should be delayed but leave should be instant
 */
export function useDebouncedHover<T>(
  onHover: (value: T | null) => void,
  delay: number = 100
): {
  handleMouseEnter: (value: T) => void
  handleMouseLeave: () => void
} {
  const timeoutRef = useRef<ReturnType<typeof setTimeout> | null>(null)
  const onHoverRef = useRef(onHover)

  // Keep callback ref up to date
  useEffect(() => {
    onHoverRef.current = onHover
  }, [onHover])

  // Cleanup on unmount
  useEffect(() => {
    return () => {
      if (timeoutRef.current) {
        clearTimeout(timeoutRef.current)
      }
    }
  }, [])

  const handleMouseEnter = useCallback((value: T) => {
    if (timeoutRef.current) {
      clearTimeout(timeoutRef.current)
    }

    timeoutRef.current = setTimeout(() => {
      onHoverRef.current(value)
    }, delay)
  }, [delay])

  const handleMouseLeave = useCallback(() => {
    // Clear any pending hover
    if (timeoutRef.current) {
      clearTimeout(timeoutRef.current)
      timeoutRef.current = null
    }
    // Immediately clear the hover state
    onHoverRef.current(null)
  }, [])

  return { handleMouseEnter, handleMouseLeave }
}
