// Dynamic Nodes Tab component for Parser Config Panel
// Displays list of dynamic node types with modal editing

import { useState, useCallback } from 'react'
import { useDebouncedHover } from '@/hooks/useDebounce'
import {
  Plus,
  Trash2,
  Edit2,
  Loader2,
  Layers,
  ToggleLeft,
  ToggleRight,
} from 'lucide-react'
import {
  useDynamicNodeTypes,
  useDeleteDynamicNodeType,
  useToggleDynamicNodeType,
} from '@/hooks/useDynamicNodeTypes'
import type { DynamicNodeType } from '@/types/dynamic-node-type'
import { Button } from '@/components/ui'
import { DynamicNodeTypeModal } from '@/components/dynamic-node-types/DynamicNodeTypeModal'

interface DynamicNodesTabProps {
  projectId: string
  /** Called when hovering over a type - pass patterns for highlighting */
  onRuleHover: (patterns: string[] | null) => void
  /** Called when types are created/updated/deleted */
  onRulesChange: () => void
}

export function DynamicNodesTab({
  projectId,
  onRuleHover,
  onRulesChange,
}: DynamicNodesTabProps) {
  // React Query hooks
  const { data: types = [], isLoading } = useDynamicNodeTypes(projectId)
  const deleteMutation = useDeleteDynamicNodeType(projectId)
  const toggleMutation = useToggleDynamicNodeType(projectId)

  // Modal state
  const [isModalOpen, setIsModalOpen] = useState(false)
  const [editingType, setEditingType] = useState<DynamicNodeType | undefined>(undefined)

  // Debounced hover handlers for performance optimization
  const { handleMouseEnter: handlePatternHover, handleMouseLeave: handlePatternLeave } = useDebouncedHover<string[] | null>(
    onRuleHover,
    100 // 100ms delay before triggering highlight
  )

  const handleTypeMouseEnter = useCallback((type: DynamicNodeType) => {
    if (type.file_patterns.length > 0) {
      handlePatternHover(type.file_patterns)
    }
  }, [handlePatternHover])

  const handleTypeMouseLeave = useCallback(() => {
    handlePatternLeave()
  }, [handlePatternLeave])

  const handleAddNew = useCallback(() => {
    setEditingType(undefined)
    setIsModalOpen(true)
  }, [])

  const handleEdit = useCallback((type: DynamicNodeType) => {
    setEditingType(type)
    setIsModalOpen(true)
  }, [])

  const handleCloseModal = useCallback(() => {
    setIsModalOpen(false)
    setEditingType(undefined)
  }, [])

  const handleTypeSaved = useCallback(() => {
    onRulesChange()
  }, [onRulesChange])

  const handleDelete = useCallback(async (typeId: string) => {
    if (!confirm('Are you sure you want to delete this dynamic node type?')) return
    try {
      await deleteMutation.mutateAsync(typeId)
      onRulesChange()
    } catch (err) {
      console.error('Failed to delete type:', err)
    }
  }, [deleteMutation, onRulesChange])

  const handleToggleActive = useCallback(async (type: DynamicNodeType) => {
    try {
      await toggleMutation.mutateAsync(type.id)
      onRulesChange()
    } catch (err) {
      console.error('Failed to toggle type:', err)
    }
  }, [toggleMutation, onRulesChange])

  if (isLoading) {
    return (
      <div className="flex items-center justify-center py-8">
        <Loader2 className="h-6 w-6 animate-spin text-gray-400" />
      </div>
    )
  }

  return (
    <div className="flex flex-col h-full">
      {/* Header */}
      <div className="flex items-center justify-between px-4 py-3 border-b border-gray-200">
        <div className="flex items-center gap-2">
          <Layers className="h-4 w-4 text-orange-600" />
          <span className="text-sm font-medium text-gray-700">
            Dynamic Node Types ({types.length})
          </span>
        </div>
        <Button
          size="sm"
          variant="outline"
          onClick={handleAddNew}
        >
          <Plus className="h-3 w-3 mr-1" />
          Add Type
        </Button>
      </div>

      {/* Types list */}
      <div className="flex-1 overflow-y-auto">
        {types.length === 0 ? (
          <div className="px-4 py-8 text-center text-gray-500">
            <Layers className="h-8 w-8 mx-auto mb-2 text-gray-300" />
            <p className="text-sm">No dynamic node types yet</p>
            <p className="text-xs mt-1">Click "Add Type" to create one</p>
          </div>
        ) : (
          <div className="divide-y divide-gray-200">
            {types.map((type) => (
              <div
                key={type.id}
                className={`px-4 py-3 hover:bg-gray-50 ${
                  !type.is_active ? 'opacity-50' : ''
                }`}
                onMouseEnter={() => handleTypeMouseEnter(type)}
                onMouseLeave={handleTypeMouseLeave}
              >
                <div className="flex items-center justify-between">
                  <div className="flex-1 min-w-0">
                    <div className="flex items-center gap-2">
                      <span className="font-medium text-sm text-gray-900">
                        {type.rule_name}
                      </span>
                      <span className="text-xs text-orange-600 bg-orange-100 px-2 py-0.5 rounded">
                        {type.target_node_type}
                      </span>
                    </div>
                    {type.description && (
                      <p className="text-xs text-gray-500 truncate mt-0.5">
                        {type.description}
                      </p>
                    )}
                    <div className="flex flex-wrap gap-1 mt-1">
                      {type.file_patterns.slice(0, 3).map((pattern, index) => (
                        <span
                          key={index}
                          className="text-xs text-gray-600 bg-gray-100 px-1.5 py-0.5 rounded font-mono"
                        >
                          {pattern}
                        </span>
                      ))}
                      {type.file_patterns.length > 3 && (
                        <span className="text-xs text-gray-400">
                          +{type.file_patterns.length - 3} more
                        </span>
                      )}
                    </div>
                  </div>
                  <div className="flex items-center gap-1 ml-2">
                    <span className="text-xs text-gray-400 mr-2">
                      {type.output_fields.length} fields
                      {type.edge_rules.length > 0 && `, ${type.edge_rules.length} edges`}
                    </span>
                    <button
                      onClick={(e) => {
                        e.stopPropagation()
                        handleToggleActive(type)
                      }}
                      className="p-1 hover:bg-gray-200 rounded"
                      title={type.is_active ? 'Active - click to disable' : 'Inactive - click to enable'}
                    >
                      {type.is_active ? (
                        <ToggleRight className="h-4 w-4 text-green-600" />
                      ) : (
                        <ToggleLeft className="h-4 w-4 text-gray-400" />
                      )}
                    </button>
                    <button
                      onClick={() => handleEdit(type)}
                      className="p-1 hover:bg-gray-200 rounded"
                      title="Edit"
                    >
                      <Edit2 className="h-4 w-4 text-blue-500" />
                    </button>
                    <button
                      onClick={() => handleDelete(type.id)}
                      className="p-1 hover:bg-gray-200 rounded"
                      title="Delete"
                    >
                      <Trash2 className="h-4 w-4 text-red-500" />
                    </button>
                  </div>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>

      {/* Modal */}
      <DynamicNodeTypeModal
        isOpen={isModalOpen}
        onClose={handleCloseModal}
        projectId={projectId}
        nodeType={editingType}
        existingTypes={types}
        onTypeSaved={handleTypeSaved}
      />
    </div>
  )
}
