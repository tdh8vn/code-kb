// P-FILTER: Enrichment Template Filter Bar
import { useState, useRef, useEffect } from 'react'
import { Search, X, ChevronDown } from 'lucide-react'

export interface TemplateFilters {
  search: string
  classifications: string[]
  templateType: 'all' | 'system' | 'custom'
  status: 'all' | 'active' | 'inactive'
}

export const defaultFilters: TemplateFilters = {
  search: '',
  classifications: [],
  templateType: 'all',
  status: 'all'
}

interface TemplateFilterBarProps {
  filters: TemplateFilters
  onChange: (filters: TemplateFilters) => void
  onClear: () => void
  availableClassifications: string[]
  resultCount: number
  totalCount: number
}

export function TemplateFilterBar({
  filters,
  onChange,
  onClear,
  availableClassifications,
  resultCount,
  totalCount
}: TemplateFilterBarProps) {
  const hasActiveFilters =
    filters.search !== '' ||
    filters.classifications.length > 0 ||
    filters.templateType !== 'all' ||
    filters.status !== 'all'

  const updateFilter = <K extends keyof TemplateFilters>(
    key: K,
    value: TemplateFilters[K]
  ) => {
    onChange({ ...filters, [key]: value })
  }

  const toggleClassification = (classification: string) => {
    const newClassifications = filters.classifications.includes(classification)
      ? filters.classifications.filter(c => c !== classification)
      : [...filters.classifications, classification]
    updateFilter('classifications', newClassifications)
  }

  return (
    <div className="bg-gray-50 dark:bg-gray-900 border border-gray-200 dark:border-gray-700 rounded-lg p-4 mb-6">
      <div className="flex flex-wrap items-center gap-3">
        {/* Search Input */}
        <div className="relative flex-1 min-w-[200px] max-w-md">
          <Search className="absolute left-3 top-1/2 -translate-y-1/2 h-4 w-4 text-gray-400" />
          <input
            type="text"
            placeholder="Search templates..."
            value={filters.search}
            onChange={(e) => updateFilter('search', e.target.value)}
            className="w-full pl-9 pr-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 text-sm text-gray-900 dark:text-gray-100 placeholder-gray-400 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent"
          />
        </div>

        {/* Classifications Multi-Select Dropdown */}
        <ClassificationsDropdown
          selected={filters.classifications}
          options={availableClassifications}
          onToggle={toggleClassification}
          onClear={() => updateFilter('classifications', [])}
        />

        {/* Template Type Select */}
        <select
          value={filters.templateType}
          onChange={(e) => updateFilter('templateType', e.target.value as TemplateFilters['templateType'])}
          className="px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 text-sm text-gray-900 dark:text-gray-100 focus:outline-none focus:ring-2 focus:ring-blue-500"
        >
          <option value="all">All Types</option>
          <option value="system">System</option>
          <option value="custom">Custom</option>
        </select>

        {/* Status Select */}
        <select
          value={filters.status}
          onChange={(e) => updateFilter('status', e.target.value as TemplateFilters['status'])}
          className="px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 text-sm text-gray-900 dark:text-gray-100 focus:outline-none focus:ring-2 focus:ring-blue-500"
        >
          <option value="all">All Status</option>
          <option value="active">Active</option>
          <option value="inactive">Inactive</option>
        </select>

        {/* Clear Filters */}
        {hasActiveFilters && (
          <button
            type="button"
            onClick={onClear}
            className="inline-flex items-center px-3 py-2 text-sm text-gray-600 dark:text-gray-400 hover:text-gray-900 dark:hover:text-gray-100 hover:bg-gray-100 dark:hover:bg-gray-700 rounded-md transition-colors"
          >
            <X className="h-4 w-4 mr-1" />
            Clear
          </button>
        )}
      </div>

      {/* Results Count */}
      {hasActiveFilters && (
        <p className="mt-3 text-sm text-gray-500 dark:text-gray-400">
          Showing {resultCount} of {totalCount} templates
        </p>
      )}
    </div>
  )
}

// Classifications Multi-Select Dropdown Component
interface ClassificationsDropdownProps {
  selected: string[]
  options: string[]
  onToggle: (classification: string) => void
  onClear: () => void
}

function ClassificationsDropdown({
  selected,
  options,
  onToggle,
  onClear
}: ClassificationsDropdownProps) {
  const [isOpen, setIsOpen] = useState(false)
  const dropdownRef = useRef<HTMLDivElement>(null)

  // Close dropdown when clicking outside
  useEffect(() => {
    function handleClickOutside(event: MouseEvent) {
      if (dropdownRef.current && !dropdownRef.current.contains(event.target as Node)) {
        setIsOpen(false)
      }
    }
    document.addEventListener('mousedown', handleClickOutside)
    return () => document.removeEventListener('mousedown', handleClickOutside)
  }, [])

  return (
    <div className="relative" ref={dropdownRef}>
      <button
        type="button"
        onClick={() => setIsOpen(!isOpen)}
        className="flex items-center gap-2 px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 text-sm text-gray-900 dark:text-gray-100 min-w-[150px] focus:outline-none focus:ring-2 focus:ring-blue-500"
      >
        <span className="flex-1 text-left">
          {selected.length === 0
            ? 'Classifications'
            : `${selected.length} selected`}
        </span>
        <ChevronDown className={`h-4 w-4 transition-transform ${isOpen ? 'rotate-180' : ''}`} />
      </button>

      {isOpen && (
        <div className="absolute z-50 mt-1 w-64 bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-lg shadow-lg">
          <div className="p-2 border-b border-gray-200 dark:border-gray-700 flex justify-between items-center">
            <span className="text-xs text-gray-500 dark:text-gray-400">Select classifications</span>
            {selected.length > 0 && (
              <button
                type="button"
                onClick={(e) => {
                  e.stopPropagation()
                  onClear()
                }}
                className="text-xs text-blue-600 dark:text-blue-400 hover:underline"
              >
                Clear all
              </button>
            )}
          </div>
          <div className="max-h-48 overflow-y-auto p-2">
            {options.length === 0 ? (
              <p className="text-sm text-gray-500 dark:text-gray-400 p-2 text-center">
                No classifications available
              </p>
            ) : (
              options.map(option => (
                <label
                  key={option}
                  className="flex items-center gap-2 p-2 hover:bg-gray-100 dark:hover:bg-gray-700 rounded cursor-pointer"
                >
                  <input
                    type="checkbox"
                    checked={selected.includes(option)}
                    onChange={() => onToggle(option)}
                    className="h-4 w-4 text-blue-600 border-gray-300 dark:border-gray-600 rounded focus:ring-blue-500"
                  />
                  <span className="text-sm text-gray-900 dark:text-gray-100">{option}</span>
                </label>
              ))
            )}
          </div>
        </div>
      )}
    </div>
  )
}
