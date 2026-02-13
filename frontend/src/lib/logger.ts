type LogLevel = 'info' | 'warn' | 'error' | 'debug'

interface LogEntry {
  message: string
  level: LogLevel
  context?: Record<string, unknown>
  timestamp: string
}

class Logger {
  private static instance: Logger
  private isDev = import.meta.env.DEV

  private constructor() {}

  public static getInstance(): Logger {
    if (!Logger.instance) {
      Logger.instance = new Logger()
    }
    return Logger.instance
  }

  private log(level: LogLevel, message: string, context?: Record<string, unknown>) {
    const entry: LogEntry = {
      message,
      level,
      context,
      timestamp: new Date().toISOString(),
    }

    if (this.isDev) {
      const style = {
        info: 'color: #0ea5e9',
        warn: 'color: #eab308',
        error: 'color: #ef4444',
        debug: 'color: #64748b',
      }[level]

      console.groupCollapsed(`%c[${level.toUpperCase()}] ${message}`, style)
      if (context) console.log(context)
      console.log(entry.timestamp)
      console.groupEnd()
    } else {
      // TODO: Send to Sentry/PostHog
      if (level === 'error') {
        console.error(message, context)
      }
    }
  }

  public info(message: string, context?: Record<string, unknown>) {
    this.log('info', message, context)
  }

  public warn(message: string, context?: Record<string, unknown>) {
    this.log('warn', message, context)
  }

  public error(message: string, context?: Record<string, unknown>) {
    this.log('error', message, context)
  }

  public debug(message: string, context?: Record<string, unknown>) {
    this.log('debug', message, context)
  }
}

export const logger = Logger.getInstance()
