import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { projectsApi, type EnrichmentRequest } from '@/services/api/projects'

// Hook to fetch enrichment plan
export function useEnrichmentPlan(projectId: string, enabled = true) {
  return useQuery({
    queryKey: ['enrichment-plan', projectId],
    queryFn: () => projectsApi.getEnrichmentPlan(projectId),
    enabled: !!projectId && enabled,
    staleTime: 5 * 60 * 1000, // 5 minutes
  })
}

// Hook to start enrichment (standalone, separate from indexing)
export function useStartEnrichment() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (data: { id: string; options?: EnrichmentRequest }) =>
      projectsApi.startEnrichment(data.id, data.options),
    onSuccess: (_, variables) => {
      // Invalidate enrichment plan query to refresh data
      queryClient.invalidateQueries({
        queryKey: ['enrichment-plan', variables.id]
      })
      // Invalidate project status
      queryClient.invalidateQueries({
        queryKey: ['project', variables.id]
      })
    },
  })
}