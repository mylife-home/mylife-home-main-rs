import type {} from '@mui/x-tree-view/themeAugmentation';
import { type Theme, createTheme, responsiveFontSizes } from '@mui/material/styles';
import { blue, green, orange, pink, red } from '@mui/material/colors';

// Selected entries are grey, not tinted with the primary color
const selected = (theme: Theme) => ({ backgroundColor: theme.palette.action.selected });

export const theme = responsiveFontSizes(createTheme({
  breakpoints: {
    values: { xs: 0, sm: 600, md: 960, lg: 1280, xl: 1920 },
  },

  palette: {
    primary: blue,
    secondary: pink,
    error: red,
    warning: orange,
    info: blue,
    success: green,
    text: {
      secondary: 'rgba(0, 0, 0, 0.54)',
    },
    background: {
      default: '#fafafa',
    },
  },

  typography: {
    fontSize: 10
  },

  spacing: 4,

  components: {
    MuiAutocomplete: {
      styleOverrides: {
        inputRoot: {
          '&.MuiOutlinedInput-root.MuiInputBase-sizeSmall .MuiAutocomplete-input': {
            padding: '4.5px 4px 4.5px 6px',
          },
        },
        listbox: ({ theme }) => ({
          '& .MuiAutocomplete-option[aria-selected="true"]': selected(theme),
        }),
      },
    },
    MuiButton: {
      defaultProps: { size: 'small', color: 'inherit' },
    },
    MuiCheckbox: {
      defaultProps: { color: 'secondary' },
      styleOverrides: {
        root: { marginLeft: 4, marginRight: 4 },
        indeterminate: ({ theme }) => ({
          '&:not(.Mui-checked)': { color: theme.palette.text.secondary },
        }),
      },
    },
    MuiChip: {
      styleOverrides: {
        root: ({ theme }) => ({ backgroundColor: theme.palette.grey[300] }),
      },
    },
    MuiCssBaseline: {
      styleOverrides: (theme) => ({
        body: {
          ...theme.typography.body2,
          overflow: 'hidden',
        },
      }),
    },
    MuiFab: {
      defaultProps: { size: 'small' },
    },
    MuiFormControl: {
      defaultProps: { variant: 'standard', margin: 'dense', size: 'small' },
    },
    MuiIconButton: {
      defaultProps: { size: 'small' },
      styleOverrides: {
        sizeSmall: {
          // Adjust spacing to reach minimal touch target hitbox
          marginLeft: 4,
          marginRight: 4,
          padding: 12,
        },
      },
    },
    MuiInputBase: {
      styleOverrides: {
        root: { lineHeight: '1.1876em' },
        input: {
          height: '1.1876em',
          padding: '6px 0 7px',
          variants: [
            { props: { size: 'small' }, style: { paddingTop: 3 } },
            { props: { multiline: true }, style: { height: 'auto' } },
          ],
        },
      },
    },
    MuiInputLabel: {
      styleOverrides: {
        root: { lineHeight: 1 },
        standard: {
          transform: 'translate(0, 21px) scale(1)',

          '&.MuiInputLabel-shrink': {
            transform: 'translate(0, 1.5px) scale(0.75)',
          },
        },
        outlined: {
          transform: 'translate(14px, 12px) scale(1)',

          '&.MuiInputLabel-shrink': {
            transform: 'translate(14px, -6px) scale(0.75)',
          },
        },
      },
    },
    MuiLink: {
      defaultProps: { underline: 'hover' },
    },
    MuiListItemButton: {
      styleOverrides: {
        root: ({ theme }) => ({
          '&.Mui-selected, &.Mui-selected:hover, &.Mui-selected.Mui-focusVisible': selected(theme),
        }),
      },
    },
    MuiListItemIcon: {
      styleOverrides: {
        root: { minWidth: 56 },
      },
    },
    MuiMenu: {
      defaultProps: { anchorOrigin: { vertical: 'top', horizontal: 'left' } },
    },
    MuiMenuItem: {
      styleOverrides: {
        root: ({ theme }) => ({
          '&.Mui-selected, &.Mui-selected:hover, &.Mui-selected.Mui-focusVisible': selected(theme),
          '& .MuiListItemIcon-root': { minWidth: 56 },
          '& .MuiListItemText-root': { marginTop: 4, marginBottom: 4 },
        }),
      },
    },
    MuiOutlinedInput: {
      styleOverrides: {
        input: {
          variants: [{ props: { size: 'small' }, style: { paddingTop: 10.5, paddingBottom: 10.5 } }],
        },
      },
    },
    MuiRadio: {
      defaultProps: { color: 'secondary' },
      styleOverrides: {
        root: { marginLeft: 4, marginRight: 4 },
      },
    },
    MuiSelect: {
      defaultProps: { variant: 'standard' },
    },
    MuiSimpleTreeView: {
      defaultProps: { itemChildrenIndentation: 17 },
    },
    MuiSlider: {
      defaultProps: { size: 'small' },
      styleOverrides: {
        markLabel: { top: 26 },
      },
    },
    MuiTable: {
      defaultProps: { size: 'small' },
    },
    MuiTab: {
      styleOverrides: {
        root: {
          minWidth: 160,
          maxWidth: 264,
          padding: '6px 12px',
          lineHeight: 1.75,
        },
        fullWidth: { maxWidth: 'none' },
      },
    },
    MuiTableCell: {
      styleOverrides: {
        sizeSmall: {
          padding: '6px 24px 6px 16px',
          '&:last-child': { paddingRight: 16 },
        },
      },
    },
    MuiTabs: {
      defaultProps: { textColor: 'inherit', indicatorColor: 'secondary' },
    },
    MuiTextField: {
      defaultProps: { variant: 'standard', margin: 'dense', size: 'small' },
    },
    MuiToolbar: {
      defaultProps: { variant: 'dense' },
    },
    MuiTreeItem: {
      styleOverrides: {
        content: { paddingTop: 0, paddingBottom: 0 },
      },
    },
    MuiTooltip: {
      defaultProps: { disableInteractive: true },
      styleOverrides: {
        tooltip: {
          fontSize: '0.6rem',
        },
      },
    },
  },
}));
