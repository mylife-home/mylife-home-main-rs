import { createObjectCsvStringifier } from 'csv-writer-browser';
import { LogItem } from './types';

const CSV_COLUMNS = ['id', 'time', 'name', 'instanceName', 'hostname', 'pid', 'level', 'msg', 'err.message', 'err.name', 'err.stack'];

const formatters = {
  csv(items: LogItem[]) {
    const writer = createObjectCsvStringifier({
      header: CSV_COLUMNS.map(name => ({ id: name, title: name }))
    });

    const flatten = items.map(item => {
      const { time, err, ...rest } = item;
      return { 
        ...rest,
        time: time.toISOString(),
        'err.message': err?.message,
        'err.name': err?.name,
        'err.stack': err?.stack
      };
    });

    return writer.getHeaderString() + writer.stringifyRecords(flatten);
  },

  jsonl(items: LogItem[]) {
    return items
      .map(item => JSON.stringify(item))
      .join('\n');
  }
}

export function downloadLogs(type: 'csv' | 'jsonl', items: LogItem[]) {
  const content = formatters[type](items);
  const blob = new Blob([content]);
  const name = `logs-${formatTimestamp(new Date())}.${type}`;
  downloadFile(blob, name);
}

function formatTimestamp(date: Date) {
  const year = str(date.getFullYear(), 4);
  const month = str(date.getMonth() + 1, 2);
  const day = str(date.getDate(), 2);
  const hours = str(date.getHours(), 2);
  const minutes = str(date.getMinutes(), 2);
  const seconds = str(date.getSeconds(), 2);
  return year + month + day + '-' + hours + minutes + seconds;

  function str(value: number, length: number) {
    return value.toString().padStart(length, '0');
  }
}

function downloadFile(blob: Blob, name: string) {
  const a = document.createElement('a');
  document.body.appendChild(a);
  a.style.display = 'none';
  const url = window.URL.createObjectURL(blob);
  try {
    a.href = url;
    a.download = name;
    a.click();
  } finally {
    window.URL.revokeObjectURL(url);
  }
}
