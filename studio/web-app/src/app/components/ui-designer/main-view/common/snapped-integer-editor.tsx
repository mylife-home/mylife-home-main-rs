import { FunctionComponent } from 'react';
import TextField from '@mui/material/TextField';

export interface SnapedIntegerEditorProps {
  snap: number;
  value: number;
  onChange: (value: number) => void;
}

const SnapedIntegerEditor: FunctionComponent<SnapedIntegerEditorProps> = ({ snap, value, onChange }) => {
  return (
    <TextField
      sx={{ flex: 1 }}
      value={format(value)}
      onChange={(e) => onChange(parse(e.target.value))}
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
  return value.toString(10);
}

function parse(value: string) {
  const number = parseInt(value, 10);
  return isNaN(number) ? 0 : number;
}
