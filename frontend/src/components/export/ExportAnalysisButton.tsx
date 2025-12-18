import { useState, useCallback } from 'react'
import { Button } from '@/components/ui'
import { FileSpreadsheet, Loader2, AlertCircle } from 'lucide-react'
import { exportApi } from '@/services/api/export'
import type { ExportAnalysisRequest } from '@/types/export'

interface ExportAnalysisButtonProps {
  projectId: string
  disabled?: boolean
  className?: string
}

export function ExportAnalysisButton({
  projectId,
  disabled,
  className,
}: ExportAnalysisButtonProps) {
  const [isExporting, setIsExporting] = useState(false)
  const [progress, setProgress] = useState(0)
  const [statusMessage, setStatusMessage] = useState('')
  const [error, setError] = useState<string | null>(null)

  const handleExport = useCallback(async () => {
    setIsExporting(true)
    setProgress(0)
    setStatusMessage('Starting export...')
    setError(null)

    try {
      // Default request - include all analyses
      const request: ExportAnalysisRequest = {
        include_features: true,
        include_screens: true,
        include_batch_jobs: true,
        include_api_endpoints: true,
        include_database_tables: true,
        include_common_functions: true,
        include_common_classes: true,
        min_usage_count: 3,
      }

      // Start export job
      const { job_id } = await exportApi.startAnalysisExport(projectId, request)

      // Poll for status
      const pollStatus = async () => {
        try {
          const status = await exportApi.getExportStatus(projectId, job_id)

          setProgress(status.progress)
          setStatusMessage(status.message || `Progress: ${status.progress}%`)

          if (status.status === 'completed') {
            // Trigger download with authentication
            setStatusMessage('Downloading file...')
            try {
              await exportApi.downloadExport(projectId, job_id)
              setStatusMessage('Export completed! File downloaded.')
            } catch (downloadErr) {
              setError('Failed to download file')
            }
            setTimeout(() => {
              setIsExporting(false)
              setProgress(0)
              setStatusMessage('')
            }, 2000)
          } else if (status.status === 'failed') {
            setError(status.error || 'Export failed')
            setIsExporting(false)
          } else {
            // Continue polling
            setTimeout(pollStatus, 1000)
          }
        } catch (err) {
          setError('Failed to check export status')
          setIsExporting(false)
        }
      }

      pollStatus()
    } catch (err) {
      setError('Failed to start export')
      setIsExporting(false)
    }
  }, [projectId])

  return (
    <div className={className}>
      <Button
        onClick={handleExport}
        disabled={disabled || isExporting}
        variant="outline"
        className="w-full"
      >
        {isExporting ? (
          <>
            <Loader2 className="mr-2 h-4 w-4 animate-spin" />
            Generating Report...
          </>
        ) : (
          <>
            <FileSpreadsheet className="mr-2 h-4 w-4" />
            Export Analysis Report
          </>
        )}
      </Button>

      {isExporting && (
        <div className="mt-2 space-y-1">
          <div className="w-full bg-gray-200 rounded-full h-2">
            <div
              className="bg-blue-600 h-2 rounded-full transition-all duration-300"
              style={{ width: `${progress}%` }}
            />
          </div>
          <p className="text-xs text-gray-500">{statusMessage}</p>
        </div>
      )}

      {error && (
        <div className="mt-2 flex items-center gap-2 text-xs text-red-600">
          <AlertCircle className="h-3 w-3" />
          {error}
        </div>
      )}
    </div>
  )
}
