import { apiClient } from '@/lib/api'
import type {
  ExportAnalysisRequest,
  ExportJobResponse,
  ExportJobStatus,
} from '@/types/export'

export const exportApi = {
  // Start an analysis export job
  startAnalysisExport: async (
    projectId: string,
    request?: ExportAnalysisRequest
  ): Promise<ExportJobResponse> => {
    const response = await apiClient.post<ExportJobResponse>(
      `/projects/${projectId}/export/analysis`,
      request || {}
    )
    return response.data
  },

  // Get export job status
  getExportStatus: async (
    projectId: string,
    jobId: string
  ): Promise<ExportJobStatus> => {
    const response = await apiClient.get<ExportJobStatus>(
      `/projects/${projectId}/export/analysis/status/${jobId}`
    )
    return response.data
  },

  // Download export file with authentication
  downloadExport: async (
    projectId: string,
    jobId: string,
    filename?: string
  ): Promise<void> => {
    const response = await apiClient.get(
      `/projects/${projectId}/export/analysis/download/${jobId}`,
      {
        responseType: 'blob',
      }
    )

    // Create blob URL and trigger download
    const blob = new Blob([response.data], {
      type: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
    })
    const url = window.URL.createObjectURL(blob)
    const link = document.createElement('a')
    link.href = url
    link.download = filename || `analysis_report_${jobId}.xlsx`
    document.body.appendChild(link)
    link.click()
    document.body.removeChild(link)
    window.URL.revokeObjectURL(url)
  },
}
