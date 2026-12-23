// A tool's window settings, while the tool is switched on.
import { AppConfig } from '@/web/Config'
import { isWidgetTypeOn } from '../modules'

export function toolOn<T> (type: string): T | undefined {
  const config = AppConfig()
  return isWidgetTypeOn(config, type) ? config.widgets.find(w => w.wmType === type) as T | undefined : undefined
}
