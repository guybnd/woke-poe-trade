{
  'targets': [
    {
      'target_name': 'clipboard_watch',
      'sources': ['clipboard_watch.c'],
      'defines': ['WIN32_LEAN_AND_MEAN', 'UNICODE', '_UNICODE'],
      'link_settings': {
        'libraries': ['user32.lib']
      }
    }
  ]
}
