import { FunctionComponent } from 'react';
import TextField from '@mui/material/TextField';

export interface StringEditorProps {
  value: string | null;
  onChange: (value: string | null) => void; // null if empty
  rows?: number;
}

const StringEditor: FunctionComponent<StringEditorProps> = ({ value, onChange, rows }) => {
  return (
    <TextField
      multiline={!!rows}
      rows={rows}
      sx={{ flex: 1 }}
      value={value || ''}
      onChange={e => onChange(e.target.value || null)}
    />
  );
}

export default StringEditor;
