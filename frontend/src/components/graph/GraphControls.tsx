import { useState } from 'react'
import { Search, Filter, ZoomIn, ZoomOut, Maximize2, RotateCcw } from 'lucide-react'
import { Button, Input } from '@/components/ui'
import { NODE_TYPE_COLORS } from '@/types/graph'

interface GraphControlsProps {
  onSearch: (query: string) => void
  onFilterChange: (nodeTypes: string[]) => void
  onZoomIn: () => void
  onZoomOut: () => void
  onFitView: () => void
  onReset: () => void
  selectedNodeTypes: string[]
}

const ALL_NODE_TYPES = [
  'Function',
  'Class',
  'Method',
  'Module',
  'File',
  'Package',
  'Interface',
  'Enum',
  'Constructor',
]

export function GraphControls({
  onSearch,
  onFilterChange,
  onZoomIn,
  onZoomOut,
  onFitView,
  onReset,
  selectedNodeTypes,
}: GraphControlsProps) {
  const [searchQuery, setSearchQuery] = useState('')
  const [showFilters, setShowFilters] = useState(false)

  const handleSearchChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const value = e.target.value
    setSearchQuery(value)
    onSearch(value)
  }

  const handleToggleNodeType = (nodeType: string) => {
    const newTypes = selectedNodeTypes.includes(nodeType)
      ? selectedNodeTypes.filter((t) => t !== nodeType)
      : [...selectedNodeTypes, nodeType]
    onFilterChange(newTypes)
  }

  const handleSelectAll = () => {
    onFilterChange(ALL_NODE_TYPES)
  }

  const handleSelectNone = () => {
    onFilterChange([])
  }

  return (
    <div className="bg-white border-b border-gray-200 p-3">
      <div className="flex items-center gap-3">
        {/* Search */}
        <div className="relative flex-1 max-w-md">
          <Search className="absolute left-3 top-1/2 -translate-y-1/2 h-4 w-4 text-gray-400" />
          <Input
            type="text"
            placeholder="Search nodes..."
            value={searchQuery}
            onChange={handleSearchChange}
            className="pl-9 h-9"
          />
        </div>

        {/* Filter Toggle */}
        <Button
          variant={showFilters ? 'primary' : 'outline'}
          size="sm"
          onClick={() => setShowFilters(!showFilters)}
        >
          <Filter className="h-4 w-4 mr-1" />
          Filter
        </Button>

        {/* Zoom Controls */}
        <div className="flex items-center gap-1 border-l border-gray-200 pl-3">
          <Button variant="ghost" size="sm" onClick={onZoomIn} title="Zoom In">
            <ZoomIn className="h-4 w-4" />
          </Button>
          <Button variant="ghost" size="sm" onClick={onZoomOut} title="Zoom Out">
            <ZoomOut className="h-4 w-4" />
          </Button>
          <Button variant="ghost" size="sm" onClick={onFitView} title="Fit to View">
            <Maximize2 className="h-4 w-4" />
          </Button>
          <Button variant="ghost" size="sm" onClick={onReset} title="Reset View">
            <RotateCcw className="h-4 w-4" />
          </Button>
        </div>
      </div>

      {/* Filter Panel */}
      {showFilters && (
        <div className="mt-3 pt-3 border-t border-gray-200">
          <div className="flex items-center justify-between mb-2">
            <span className="text-sm font-medium text-gray-700">Node Types</span>
            <div className="flex gap-2">
              <button
                onClick={handleSelectAll}
                className="text-xs text-blue-600 hover:underline"
              >
                Select All
              </button>
              <button
                onClick={handleSelectNone}
                className="text-xs text-blue-600 hover:underline"
              >
                Select None
              </button>
            </div>
          </div>
          <div className="flex flex-wrap gap-2">
            {ALL_NODE_TYPES.map((nodeType) => {
              const isSelected = selectedNodeTypes.includes(nodeType)
              const color = NODE_TYPE_COLORS[nodeType] || '#64748b'
              return (
                <button
                  key={nodeType}
                  onClick={() => handleToggleNodeType(nodeType)}
                  className={`
                    inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full text-xs font-medium
                    transition-colors border
                    ${
                      isSelected
                        ? 'text-white border-transparent'
                        : 'text-gray-600 border-gray-200 bg-white hover:bg-gray-50'
                    }
                  `}
                  style={isSelected ? { backgroundColor: color } : undefined}
                >
                  <span
                    className="w-2 h-2 rounded-full"
                    style={{ backgroundColor: color }}
                  />
                  {nodeType}
                </button>
              )
            })}
          </div>
        </div>
      )}
    </div>
  )
}
