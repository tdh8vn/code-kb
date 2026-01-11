// React Query hooks for Dynamic Node Types

import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { dynamicNodeTypesApi } from '@/services/api/dynamic-node-types'
import type {
  CreateDynamicNodeTypeRequest,
  UpdateDynamicNodeTypeRequest,
  ListDynamicNodeTypesQuery,
  PreviewMatchesRequest,
} from '@/types/dynamic-node-type'

// Query keys
export const dynamicNodeTypeKeys = {
  all: ['dynamic-node-types'] as const,
  lists: () => [...dynamicNodeTypeKeys.all, 'list'] as const,
  list: (projectId: string, filters?: ListDynamicNodeTypesQuery) =>
    [...dynamicNodeTypeKeys.lists(), projectId, filters] as const,
  details: () => [...dynamicNodeTypeKeys.all, 'detail'] as const,
  detail: (projectId: string, typeId: string) =>
    [...dynamicNodeTypeKeys.details(), projectId, typeId] as const,
}

/**
 * Get all dynamic node types for a project
 */
export function useDynamicNodeTypes(projectId: string, query?: ListDynamicNodeTypesQuery) {
  return useQuery({
    queryKey: dynamicNodeTypeKeys.list(projectId, query),
    queryFn: () => dynamicNodeTypesApi.list(projectId, query),
    enabled: !!projectId,
    staleTime: 2 * 60 * 1000, // 2 minutes
  })
}

/**
 * Get a single dynamic node type by ID
 */
export function useDynamicNodeType(projectId: string, typeId: string) {
  return useQuery({
    queryKey: dynamicNodeTypeKeys.detail(projectId, typeId),
    queryFn: () => dynamicNodeTypesApi.get(projectId, typeId),
    enabled: !!projectId && !!typeId,
  })
}

/**
 * Create a new dynamic node type
 */
export function useCreateDynamicNodeType(projectId: string) {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (data: CreateDynamicNodeTypeRequest) =>
      dynamicNodeTypesApi.create(projectId, data),
    onSuccess: () => {
      queryClient.invalidateQueries({
        queryKey: dynamicNodeTypeKeys.list(projectId),
      })
    },
  })
}

/**
 * Update a dynamic node type
 */
export function useUpdateDynamicNodeType(projectId: string) {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ typeId, data }: { typeId: string; data: UpdateDynamicNodeTypeRequest }) =>
      dynamicNodeTypesApi.update(projectId, typeId, data),
    onSuccess: (updatedType, { typeId }) => {
      queryClient.setQueryData(
        dynamicNodeTypeKeys.detail(projectId, typeId),
        updatedType
      )
      queryClient.invalidateQueries({
        queryKey: dynamicNodeTypeKeys.list(projectId),
      })
    },
  })
}

/**
 * Delete a dynamic node type
 */
export function useDeleteDynamicNodeType(projectId: string) {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (typeId: string) => dynamicNodeTypesApi.delete(projectId, typeId),
    onSuccess: (_, typeId) => {
      queryClient.removeQueries({
        queryKey: dynamicNodeTypeKeys.detail(projectId, typeId),
      })
      queryClient.invalidateQueries({
        queryKey: dynamicNodeTypeKeys.list(projectId),
      })
    },
  })
}

/**
 * Toggle a dynamic node type's active status
 */
export function useToggleDynamicNodeType(projectId: string) {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (typeId: string) => dynamicNodeTypesApi.toggle(projectId, typeId),
    onSuccess: (updatedType, typeId) => {
      queryClient.setQueryData(
        dynamicNodeTypeKeys.detail(projectId, typeId),
        updatedType
      )
      queryClient.invalidateQueries({
        queryKey: dynamicNodeTypeKeys.list(projectId),
      })
    },
  })
}

/**
 * Preview which files match given patterns
 */
export function usePreviewMatches(projectId: string) {
  return useMutation({
    mutationFn: (data: PreviewMatchesRequest) =>
      dynamicNodeTypesApi.previewMatches(projectId, data),
  })
}
