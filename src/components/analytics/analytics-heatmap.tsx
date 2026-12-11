import HeatMap, { type HeatMapValue } from '@uiw/react-heat-map'
import { differenceInWeeks } from 'date-fns'
import { useMemo } from 'react'
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger
} from '@/components/ui/tooltip'
import type { DailyCount } from '@/hooks/use-analytics'

interface AnalyticsHeatmapProps {
  messagesData: DailyCount[]
  conversationsData: DailyCount[]
  startDate: Date
  endDate: Date
  compact?: boolean
}

// Explicit color thresholds – zero = neutral ground, positive counts = safety-orange ramp
const PANEL_COLORS = {
  0: 'var(--muted)', // no data
  1: '#ffd9c4', // 1–3
  4: '#ffab85', // 4–9
  10: '#f4622a', // 10–24
  25: '#d94c14', // 25–49
  50: '#a13508' // 50+
}

const WEEK_LABELS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat']
const MONTH_LABELS = [
  'Jan',
  'Feb',
  'Mar',
  'Apr',
  'May',
  'Jun',
  'Jul',
  'Aug',
  'Sep',
  'Oct',
  'Nov',
  'Dec'
]

function RectWithTooltip({
  props,
  data,
  label
}: {
  props: React.SVGProps<SVGRectElement>
  data: HeatMapValue & { column: number; row: number; index: number }
  label: string
}) {
  const count = data.count ?? 0
  const { date } = data
  const tooltipContent = count
    ? `${date}: ${count} ${count === 1 ? label : `${label}s`}`
    : `${date}: no ${label}s`

  return (
    <TooltipProvider>
      <Tooltip delayDuration={200}>
        <TooltipTrigger asChild>
          <rect
            {...props}
            className="transition-all hover:stroke-2 hover:stroke-primary cursor-pointer"
          />
        </TooltipTrigger>
        <TooltipContent side="top">
          <p className="text-xs">{tooltipContent}</p>
        </TooltipContent>
      </Tooltip>
    </TooltipProvider>
  )
}

function HeatmapBlock({
  label,
  data,
  compact,
  width,
  startDate,
  endDate
}: {
  label: string
  data: Array<{ date: string; count: number }>
  compact: boolean
  width: number
  startDate: Date
  endDate: Date
}) {
  return (
    <div className="space-y-2">
      <h3 className="text-xs font-semibold text-muted-foreground uppercase tracking-wider text-center">
        {label}
      </h3>
      <div className={compact ? '' : 'overflow-x-auto'}>
        <div
          style={{ minWidth: compact ? 'auto' : `${width}px` }}
          className="flex justify-center"
        >
          <HeatMap
            width={width}
            rectSize={12}
            space={2}
            panelColors={PANEL_COLORS}
            weekLabels={WEEK_LABELS}
            monthLabels={MONTH_LABELS}
            style={{ backgroundColor: 'transparent' }}
            value={data}
            startDate={startDate}
            endDate={endDate}
            rectRender={(props, data) => (
              <RectWithTooltip
                props={props}
                data={data}
                label={label.toLowerCase().replace(/ per day/i, '')}
              />
            )}
          />
        </div>
      </div>
    </div>
  )
}

export function AnalyticsHeatmap({
  messagesData,
  conversationsData,
  startDate,
  endDate,
  compact = false
}: AnalyticsHeatmapProps) {
  // Convert dates to YYYY/MM/DD format required by the library
  const formatForHeatmap = (data: DailyCount[]) =>
    data.map((item) => ({
      date: item.date.replace(/-/g, '/'),
      count: item.count
    }))

  const messagesHeatmapData = formatForHeatmap(messagesData)
  const conversationsHeatmapData = formatForHeatmap(conversationsData)

  // Compute width for each heatmap based on the date range (weeks)
  const width = useMemo(() => {
    const weeks = Math.max(1, differenceInWeeks(endDate, startDate) + 1)
    const computedWidth = (12 + 2) * weeks + 40 // rectSize=12, space=2
    if (compact) {
      return Math.min(computedWidth, 680) // cap for compact view
    }
    // Full‑year mode: allow larger width (e.g., up to 1200px)
    return Math.min(computedWidth, 1200)
  }, [compact, startDate, endDate])

  const blocks = [
    { label: 'Messages per day', data: messagesHeatmapData },
    { label: 'Conversations per day', data: conversationsHeatmapData }
  ]

  return compact ? (
    // Compact mode: flex row, wrap, center horizontally
    <div className="flex flex-wrap justify-center gap-6">
      {blocks.map((block) => (
        <HeatmapBlock
          key={block.label}
          label={block.label}
          data={block.data}
          compact={compact}
          width={width}
          startDate={startDate}
          endDate={endDate}
        />
      ))}
    </div>
  ) : (
    // Full‑year mode: stacked
    <div className="space-y-6">
      {blocks.map((block) => (
        <HeatmapBlock
          key={block.label}
          label={block.label}
          data={block.data}
          compact={compact}
          width={width}
          startDate={startDate}
          endDate={endDate}
        />
      ))}
    </div>
  )
}
