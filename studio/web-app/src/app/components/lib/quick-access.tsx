import { FunctionComponent, useState } from 'react';
import { SxProps, Theme } from '@mui/material/styles';
import TextField from '@mui/material/TextField';
import Autocomplete from '@mui/material/Autocomplete';

interface Item {
  id: string;
  label: string;
}

const QuickAccess: FunctionComponent<{ sx?: SxProps<Theme>; list: Item[]; onSelect: (id: string) => void; }> = ({ sx, list, onSelect }) => {
  const [inputValue, setInputValue] = useState('');

  return (
    <Autocomplete
      sx={sx}
      value={null}
      onChange={(event, item) => {
        onSelect((item as Item).id);
        setInputValue('');
      }}
      inputValue={inputValue}
      onInputChange={(event, newInputValue) => {
        setInputValue(newInputValue);
      }}
      options={list}
      getOptionLabel={(item) => item.label}
      renderInput={(params) => (
        <TextField
          {...params}
          variant="outlined"
          label="Accès rapide"
          slotProps={{
            ...params.slotProps,
            htmlInput: {
              ...params.slotProps.htmlInput,
              autoComplete: 'new-password', // disable autocomplete and autofill
            },
          }}
        />
      )}
    />
  );
};

export default QuickAccess;
