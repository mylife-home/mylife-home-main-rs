import { FunctionComponent } from 'react';
import TextField from '@mui/material/TextField';

export interface ReadonlyStringEditorProps {
  value: string;
}

const ReadonlyStringEditor: FunctionComponent<ReadonlyStringEditorProps> = ({ value }) => {
  return (
    <TextField
      disabled
      sx={{ flex: 1 }}
      value={value || ''}
      onChange={() => {}}
    />
  );
}

export default ReadonlyStringEditor;
