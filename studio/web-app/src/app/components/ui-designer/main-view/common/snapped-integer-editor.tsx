import { FunctionComponent } from 'react';
import TextField from '@mui/material/TextField';

export interface SnapedIntegerEditorProps {
  nullable?: boolean;
  snap: number;
  value: number;
  onChange: (value: number) => void;
}

const SnapedIntegerEditor: FunctionComponent<SnapedIntegerEditorProps> = ({ nullable = false, snap, value, onChange }) => {
  return (
    <TextField
      sx={{ flex: 1 }}
      value={format(value)}
      onChange={(e) => onChange(parse(e.target.value, nullable))}
      type="number"
      slotProps={{
        htmlInput: {
          min: 0,
          step: snap,
        },
      }}
    />
  );
}

export default SnapedIntegerEditor;

function format(value: number) {
  return value === null ? '' : value.toString(10);
}

function parse(value: string, nullable: boolean) {
  const number = parseInt(value, 10);
  if (!isNaN(number)) {
    return number;
  }
  return nullable ? null : 0;
}
